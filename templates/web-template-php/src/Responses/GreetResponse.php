<?php

declare(strict_types=1);

namespace App\Responses;

/** The complete set of values exposed to the landing page. */
final class GreetResponse
{
    public function __construct(
        public readonly string $hostname,
        public readonly string $name,
        public readonly ?string $greeting,
        public readonly bool $keycloakEnabled = false,
        public readonly ?string $authName = null,
        public readonly string $logoutToken = '',
    ) {
    }

    private static function escape(string $value): string
    {
        return htmlspecialchars($value, ENT_QUOTES | ENT_SUBSTITUTE, 'UTF-8');
    }

    /** @param array{auth_enabled?: bool, signed_in?: bool, user_name?: string, logout_token?: string} $auth */
    public static function build(string $hostname, ?string $name, array $auth = []): self
    {
        $auth += ['auth_enabled' => false, 'signed_in' => false, 'user_name' => '', 'logout_token' => ''];
        $signedIn = (bool) $auth['signed_in'];
        return new self(
            hostname: $hostname,
            name: $name ?? '',
            greeting: $name,
            keycloakEnabled: (bool) $auth['auth_enabled'],
            authName: $signedIn ? (string) $auth['user_name'] : null,
            logoutToken: $signedIn ? (string) $auth['logout_token'] : '',
        );
    }

    private function authBlock(): string
    {
        if (!$this->keycloakEnabled) {
            return '';
        }
        if ($this->authName !== null && $this->authName !== '') {
            $name = self::escape($this->authName);
            $token = self::escape($this->logoutToken);
            return '<p class="signed-in">Signed in as <strong>' . $name . '</strong>.</p>' . "\n"
                . '      <div class="hero-actions">' . "\n"
                . '        <a class="button button--ghost" href="/auth/me">View identity</a>' . "\n"
                . '        <form method="post" action="/auth/logout">' . "\n"
                . '          <input type="hidden" name="token" value="' . $token . '">' . "\n"
                . '          <button class="button button--ghost" type="submit">Sign out</button>' . "\n"
                . '        </form>' . "\n"
                . '      </div>';
        }
        return '<div class="hero-actions">' . "\n"
            . '        <a class="button button--ghost" href="/auth/login">Sign in with Keycloak</a>' . "\n"
            . '      </div>';
    }

    private function resultBlock(): string
    {
        if ($this->greeting === null || $this->greeting === '') {
            return '';
        }
        $name = self::escape($this->greeting);
        return '<p class="result" role="status">' . "\n"
            . '        The controller received <strong>' . $name . '</strong> and redirected back' . "\n"
            . '        here with the query string, so a refresh repeats it safely.' . "\n"
            . '      </p>';
    }

    /** Replace the template placeholders with escaped values. */
    public function render(string $template): string
    {
        $display = $this->name !== '' ? self::escape($this->name) : 'world';
        return str_replace(
            ['{{host}}', '{{display_name}}', '{{name}}', '{{auth_block}}', '{{result_block}}'],
            [
                self::escape($this->hostname),
                $display,
                self::escape($this->name),
                $this->authBlock(),
                $this->resultBlock(),
            ],
            $template
        );
    }
}
