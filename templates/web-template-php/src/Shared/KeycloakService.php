<?php

declare(strict_types=1);

namespace App\Shared;

use App\Config\Keycloak as KeycloakConfig;

/**
 * Keycloak OIDC login (authorization code + PKCE) and opaque sessions.
 *
 * The login transaction and the session live in the configured cache. Tokens
 * are never persisted: only the subject, display name, realm roles and a CSRF
 * token for logout are stored with the opaque session id.
 */
final class KeycloakService
{
    public const FLOW_COOKIE = 'kc_flow';
    public const SESSION_COOKIE = 'kc_session';

    private string $authorizationEndpoint = '';
    private string $tokenEndpoint = '';
    private string $endSessionEndpoint = '';
    private string $jwksUri = '';

    /** @var array<int, mixed>|null */
    private ?array $jwks = null;

    public function __construct(
        private readonly KeycloakConfig $config,
        private readonly Http $http,
        private readonly float $timeout = 10.0,
    ) {
        $this->discover();
    }

    private static function b64url(string $data): string
    {
        return rtrim(strtr(base64_encode($data), '+/', '-_'), '=');
    }

    private static function b64urlDecode(string $value): ?string
    {
        $remainder = strlen($value) % 4;
        if ($remainder === 1) {
            return null;
        }
        $padded = $value . str_repeat('=', (4 - $remainder) % 4);
        $decoded = base64_decode(strtr($padded, '-_', '+/'), true);
        return $decoded === false ? null : $decoded;
    }

    private static function token(int $bytes): string
    {
        return self::b64url(random_bytes($bytes));
    }

    private function discover(): void
    {
        $url = $this->config->internalIssuer . '/.well-known/openid-configuration';
        try {
            $result = $this->http->request('GET', $url, null, [], $this->timeout);
        } catch (\RuntimeException $error) {
            throw new KeycloakError('unavailable', 'Keycloak discovery failed: ' . $error->getMessage());
        }
        if ($result['status'] !== 200) {
            throw new KeycloakError('unavailable', 'Keycloak discovery returned ' . $result['status']);
        }
        $metadata = json_decode($result['body'], true);
        if (
            !is_array($metadata) ||
            !isset($metadata['authorization_endpoint'], $metadata['token_endpoint'], $metadata['end_session_endpoint'], $metadata['jwks_uri']) ||
            !is_string($metadata['authorization_endpoint']) ||
            !is_string($metadata['token_endpoint']) ||
            !is_string($metadata['end_session_endpoint']) ||
            !is_string($metadata['jwks_uri'])
        ) {
            throw new KeycloakError('unavailable', 'Keycloak discovery metadata is incomplete');
        }
        $this->authorizationEndpoint = $this->publicUrl($metadata['authorization_endpoint']);
        $this->tokenEndpoint = $metadata['token_endpoint'];
        $this->endSessionEndpoint = $this->publicUrl($metadata['end_session_endpoint']);
        $this->jwksUri = $metadata['jwks_uri'];
    }

    private function publicUrl(string $url): string
    {
        if (str_starts_with($url, $this->config->internalIssuer)) {
            return $this->config->issuer . substr($url, strlen($this->config->internalIssuer));
        }
        return $url;
    }

    public function matchesIssuer(string $value): bool
    {
        return in_array($value, [$this->config->issuer, $this->config->internalIssuer], true);
    }

    private function secure(): bool
    {
        return str_starts_with($this->config->redirectUri, 'https://');
    }

    private function cookie(string $name, string $value, string $path, int $maxAge, bool $secure): string
    {
        $cookie = $name . '=' . $value . '; Path=' . $path . '; HttpOnly; SameSite=Lax; Max-Age=' . $maxAge;
        if ($secure) {
            $cookie .= '; Secure';
        }
        return $cookie;
    }

    public function clearFlowCookie(): string
    {
        return $this->cookie(self::FLOW_COOKIE, '', '/auth', 0, $this->secure());
    }

    public function clearSessionCookie(): string
    {
        return $this->cookie(self::SESSION_COOKIE, '', '/', 0, $this->secure());
    }

    /**
     * Create a login transaction and return [redirectUrl, flowCookie].
     *
     * @return array{0: string, 1: string}
     */
    public function begin(CacheBackend $cache): array
    {
        $state = self::token(32);
        $nonce = self::token(32);
        $verifier = self::token(64);
        $challenge = self::b64url(hash('sha256', $verifier, true));
        $flowId = self::token(32);
        $transaction = (string) json_encode([
            'state' => $state,
            'nonce' => $nonce,
            'verifier' => $verifier,
        ]);
        try {
            $cache->set('keycloak:flow:' . $flowId, $transaction, 600);
        } catch (\Throwable $error) {
            throw new KeycloakError('unavailable', 'cache write failed: ' . $error->getMessage());
        }
        $params = [
            'response_type' => 'code',
            'client_id' => $this->config->clientId,
            'redirect_uri' => $this->config->redirectUri,
            'scope' => 'openid profile',
            'state' => $state,
            'nonce' => $nonce,
            'code_challenge' => $challenge,
            'code_challenge_method' => 'S256',
        ];
        $separator = str_contains($this->authorizationEndpoint, '?') ? '&' : '?';
        $url = $this->authorizationEndpoint . $separator . http_build_query($params, '', '&', PHP_QUERY_RFC3986);
        $cookie = $this->cookie(self::FLOW_COOKIE, $flowId, '/auth', 600, $this->secure());
        return [$url, $cookie];
    }

    /** Verify the callback, exchange the code and return the session cookie. */
    public function complete(
        CacheBackend $cache,
        ?string $flowId,
        ?string $state,
        ?string $code,
        ?string $previousSession = null,
    ): string {
        if ($flowId === null || $flowId === '' || $state === null || $state === '' || $code === null || $code === '') {
            throw new KeycloakError('flow', 'invalid or expired login');
        }
        $flowKey = 'keycloak:flow:' . $flowId;
        try {
            $raw = $cache->get($flowKey);
            if ($raw === null) {
                throw new KeycloakError('flow', 'invalid or expired login');
            }
            $cache->delete($flowKey);
        } catch (KeycloakError $error) {
            throw $error;
        } catch (\Throwable $error) {
            throw new KeycloakError('unavailable', 'cache read failed: ' . $error->getMessage());
        }
        $transaction = json_decode($raw, true);
        if (!is_array($transaction)) {
            throw new KeycloakError('flow', 'invalid or expired login');
        }
        $expectedState = (string) ($transaction['state'] ?? '');
        if (!hash_equals($expectedState, $state)) {
            throw new KeycloakError('flow', 'invalid or expired login');
        }
        $form = [
            'grant_type' => 'authorization_code',
            'code' => $code,
            'redirect_uri' => $this->config->redirectUri,
            'client_id' => $this->config->clientId,
            'code_verifier' => (string) ($transaction['verifier'] ?? ''),
        ];
        if ($this->config->clientSecret !== null && $this->config->clientSecret !== '') {
            $form['client_secret'] = $this->config->clientSecret;
        }
        try {
            $result = $this->http->request(
                'POST',
                $this->tokenEndpoint,
                http_build_query($form, '', '&', PHP_QUERY_RFC3986),
                ['Content-Type: application/x-www-form-urlencoded'],
                $this->timeout
            );
        } catch (\RuntimeException $error) {
            throw new KeycloakError('unavailable', 'Keycloak token request failed: ' . $error->getMessage());
        }
        if ($result['status'] !== 200) {
            throw new KeycloakError('rejected', 'Keycloak token exchange returned ' . $result['status']);
        }
        $tokens = json_decode($result['body'], true);
        if (!is_array($tokens)) {
            throw new KeycloakError('unavailable', 'Keycloak token endpoint returned invalid JSON');
        }
        $idToken = $tokens['id_token'] ?? null;
        if (!is_string($idToken) || $idToken === '') {
            throw new KeycloakError('rejected', 'authentication failed');
        }
        $claims = $this->verifyIdToken($idToken, (string) ($transaction['nonce'] ?? ''));
        $roles = [];
        $accessToken = $tokens['access_token'] ?? null;
        if (is_string($accessToken) && $accessToken !== '') {
            $parts = explode('.', $accessToken);
            $payload = isset($parts[1]) ? self::b64urlDecode($parts[1]) : null;
            $accessClaims = $payload !== null ? json_decode($payload, true) : null;
            if (is_array($accessClaims)) {
                $realm = $accessClaims['realm_access'] ?? null;
                $rawRoles = is_array($realm) ? ($realm['roles'] ?? []) : [];
                if (is_array($rawRoles)) {
                    foreach ($rawRoles as $role) {
                        if (is_string($role) && !in_array($role, $roles, true)) {
                            $roles[] = $role;
                            if (count($roles) >= 100) {
                                break;
                            }
                        }
                    }
                }
            }
        }
        $name = $claims['name'] ?? $claims['preferred_username'] ?? $claims['email'] ?? $claims['sub'] ?? '';
        $session = [
            'subject' => (string) ($claims['sub'] ?? ''),
            'name' => is_scalar($name) ? (string) $name : '',
            'roles' => $roles,
            'logout_token' => self::token(32),
        ];
        $sessionId = self::token(32);
        try {
            $cache->set(
                'keycloak:session:' . $sessionId,
                (string) json_encode($session),
                $this->config->sessionTtl
            );
            if ($previousSession !== null && $previousSession !== '') {
                $cache->delete('keycloak:session:' . $previousSession);
            }
        } catch (\Throwable $error) {
            throw new KeycloakError('unavailable', 'cache write failed: ' . $error->getMessage());
        }
        return $this->cookie(
            self::SESSION_COOKIE,
            $sessionId,
            '/',
            $this->config->sessionTtl,
            $this->secure()
        );
    }

    /**
     * Return the stored session for the opaque cookie, or null.
     *
     * @return array<string, mixed>|null
     */
    public function session(CacheBackend $cache, ?string $sessionId): ?array
    {
        if ($sessionId === null || $sessionId === '') {
            return null;
        }
        try {
            $raw = $cache->get('keycloak:session:' . $sessionId);
        } catch (\Throwable $error) {
            throw new KeycloakError('unavailable', 'cache read failed: ' . $error->getMessage());
        }
        if ($raw === null) {
            return null;
        }
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : null;
    }

    /** Delete the local session and return the provider logout URL, or null. */
    public function logout(CacheBackend $cache, ?string $sessionId, string $token): ?string
    {
        $session = $this->session($cache, $sessionId);
        if ($session === null || $sessionId === null || $sessionId === '') {
            return null;
        }
        $expected = (string) ($session['logout_token'] ?? '');
        if ($token === '' || !hash_equals($expected, $token)) {
            return null;
        }
        try {
            $cache->delete('keycloak:session:' . $sessionId);
        } catch (\Throwable $error) {
            throw new KeycloakError('unavailable', 'cache delete failed: ' . $error->getMessage());
        }
        $params = [
            'client_id' => $this->config->clientId,
            'post_logout_redirect_uri' => $this->config->postLogoutRedirectUri,
        ];
        $separator = str_contains($this->endSessionEndpoint, '?') ? '&' : '?';
        return $this->endSessionEndpoint . $separator . http_build_query($params, '', '&', PHP_QUERY_RFC3986);
    }

    /** @return array<int, mixed> */
    private function loadJwks(bool $force = false): array
    {
        if ($this->jwks !== null && !$force) {
            return $this->jwks;
        }
        try {
            $result = $this->http->request('GET', $this->jwksUri, null, [], $this->timeout);
        } catch (\RuntimeException $error) {
            throw new KeycloakError('unavailable', 'JWKS request failed: ' . $error->getMessage());
        }
        if ($result['status'] !== 200) {
            throw new KeycloakError('unavailable', 'JWKS endpoint returned ' . $result['status']);
        }
        $decoded = json_decode($result['body'], true);
        if (!is_array($decoded) || !is_array($decoded['keys'] ?? null)) {
            throw new KeycloakError('unavailable', 'JWKS endpoint returned invalid JSON');
        }
        $this->jwks = $decoded['keys'];
        return $this->jwks;
    }

    /** @return array<string, mixed> */
    private function findKey(?string $kid): array
    {
        foreach ([false, true] as $force) {
            foreach ($this->loadJwks($force) as $key) {
                if (
                    is_array($key) &&
                    ($key['kty'] ?? null) === 'RSA' &&
                    ($kid === null || ($key['kid'] ?? null) === $kid)
                ) {
                    return $key;
                }
            }
        }
        throw new KeycloakError('rejected', 'authentication failed');
    }

    /** Build a PEM SubjectPublicKeyInfo from a JWK RSA public key. */
    private static function publicKeyPem(array $key): ?string
    {
        if (!isset($key['n'], $key['e']) || !is_string($key['n']) || !is_string($key['e'])) {
            return null;
        }
        $modulus = self::b64urlDecode($key['n']);
        $exponent = self::b64urlDecode($key['e']);
        if ($modulus === null || $exponent === null || $modulus === '' || $exponent === '') {
            return null;
        }
        $encodeLength = static function (int $length): string {
            if ($length < 0x80) {
                return chr($length);
            }
            $bytes = '';
            while ($length > 0) {
                $bytes = chr($length & 0xff) . $bytes;
                $length >>= 8;
            }
            return chr(0x80 | strlen($bytes)) . $bytes;
        };
        $encodeInteger = static function (string $bytes) use ($encodeLength): string {
            $bytes = ltrim($bytes, "\x00");
            if ($bytes === '') {
                $bytes = "\x00";
            }
            if ((ord($bytes[0]) & 0x80) !== 0) {
                $bytes = "\x00" . $bytes;
            }
            return "\x02" . $encodeLength(strlen($bytes)) . $bytes;
        };
        $rsaKey = $encodeInteger($modulus) . $encodeInteger($exponent);
        $rsaSequence = "\x30" . $encodeLength(strlen($rsaKey)) . $rsaKey;
        $bitString = "\x03" . $encodeLength(strlen($rsaSequence) + 1) . "\x00" . $rsaSequence;
        $algorithm = (string) hex2bin('300d06092a864886f70d0101010500');
        $spkiContent = $algorithm . $bitString;
        $der = "\x30" . $encodeLength(strlen($spkiContent)) . $spkiContent;
        return "-----BEGIN PUBLIC KEY-----\n"
            . chunk_split(base64_encode($der), 64, "\n")
            . "-----END PUBLIC KEY-----\n";
    }

    private static function verifySignature(string $signingInput, string $signature, array $key): bool
    {
        $pem = self::publicKeyPem($key);
        if ($pem === null) {
            return false;
        }
        $result = openssl_verify($signingInput, $signature, $pem, OPENSSL_ALGO_SHA256);
        return $result === 1;
    }

    /** @return array<string, mixed> */
    private function verifyIdToken(string $token, string $nonce): array
    {
        $parts = explode('.', $token);
        if (count($parts) !== 3) {
            throw new KeycloakError('rejected', 'authentication failed');
        }
        $headerJson = self::b64urlDecode($parts[0]);
        $claimsJson = self::b64urlDecode($parts[1]);
        $signature = self::b64urlDecode($parts[2]);
        $header = $headerJson !== null ? json_decode($headerJson, true) : null;
        $claims = $claimsJson !== null ? json_decode($claimsJson, true) : null;
        if (!is_array($header) || !is_array($claims) || $signature === null) {
            throw new KeycloakError('rejected', 'authentication failed');
        }
        if (($header['alg'] ?? null) !== 'RS256') {
            throw new KeycloakError('rejected', 'authentication failed');
        }
        $kid = isset($header['kid']) && is_string($header['kid']) ? $header['kid'] : null;
        $key = $this->findKey($kid);
        $signingInput = $parts[0] . '.' . $parts[1];
        if (!self::verifySignature($signingInput, $signature, $key)) {
            throw new KeycloakError('rejected', 'authentication failed');
        }
        $issuer = $claims['iss'] ?? null;
        if (!is_string($issuer) || !in_array($issuer, [$this->config->issuer, $this->config->internalIssuer], true)) {
            throw new KeycloakError('rejected', 'authentication failed');
        }
        $audience = $claims['aud'] ?? null;
        $audiences = is_string($audience) ? [$audience] : (is_array($audience) ? $audience : []);
        if (!in_array($this->config->clientId, $audiences, true)) {
            throw new KeycloakError('rejected', 'authentication failed');
        }
        $expires = $claims['exp'] ?? null;
        if (!is_int($expires) && !is_float($expires)) {
            throw new KeycloakError('rejected', 'authentication failed');
        }
        if ($expires <= time()) {
            throw new KeycloakError('rejected', 'authentication failed');
        }
        $tokenNonce = $claims['nonce'] ?? '';
        if (!is_scalar($tokenNonce) || !hash_equals((string) $tokenNonce, $nonce)) {
            throw new KeycloakError('rejected', 'authentication failed');
        }
        return $claims;
    }
}
