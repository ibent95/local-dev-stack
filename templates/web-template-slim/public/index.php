<?php
declare(strict_types=1);

require __DIR__ . '/../vendor/autoload.php';

use Psr\Http\Message\ResponseInterface as Response;
use Psr\Http\Message\ServerRequestInterface as Request;
use Slim\Factory\AppFactory;

// Slim micro-framework (PHP). Web variant - server-rendered HTML.
$app = AppFactory::create();
$app->addRoutingMiddleware();
$app->addBodyParsingMiddleware();
$app->addErrorMiddleware(false, true, true);

$template = __DIR__ . '/../templates/index.php';
$escape = static fn (?string $value): string => htmlspecialchars(
    $value ?? '',
    ENT_QUOTES | ENT_SUBSTITUTE,
    'UTF-8'
);

$validateName = static function (mixed $rawName): string {
    if (!is_string($rawName)) {
        throw new InvalidArgumentException('Please enter a name.');
    }
    $name = trim($rawName);
    if ($name === '') {
        throw new InvalidArgumentException('Please enter a name.');
    }
    if (mb_strlen($name, 'UTF-8') > 60) {
        throw new InvalidArgumentException('Please use 60 characters or fewer.');
    }
    return $name;
};

$render = static function (
    Response $response,
    string $name,
    ?string $error,
    int $status = 200
) use ($template, $escape): Response {
    $host = gethostname() ?: 'slim';
    $displayName = $name === '' ? 'world' : $name;
    $hasName = $name !== '';
    $hasError = $error !== null;
    $errorText = $error ?? '';
    $e = $escape;

    ob_start();
    include $template;
    $html = (string) ob_get_clean();

    $response->getBody()->write($html);

    return $response
        ->withStatus($status)
        ->withHeader('Content-Type', 'text/html; charset=utf-8');
};

$app->get('/health', static function (Request $request, Response $response): Response {
    $response->getBody()->write('ok');
    return $response->withHeader('Content-Type', 'text/plain; charset=utf-8');
});

$app->get('/', static function (Request $request, Response $response) use ($render, $validateName): Response {
    $query = $request->getQueryParams();
    $rawName = array_key_exists('name', $query) ? $query['name'] : null;
    $name = '';
    $error = null;
    if ($rawName !== null) {
        if (!is_string($rawName)) {
            $error = 'Please enter a name.';
        } elseif (trim($rawName) !== '') {
            try {
                $name = $validateName($rawName);
            } catch (InvalidArgumentException $exception) {
                $error = $exception->getMessage();
            }
        }
    }
    return $render($response, $name, $error, $error === null ? 200 : 400);
});

$app->post('/greet', static function (Request $request, Response $response) use ($render, $validateName): Response {
    $body = $request->getParsedBody();
    $rawName = is_array($body) ? ($body['name'] ?? '') : '';
    try {
        $name = $validateName($rawName);
        return $response
            ->withStatus(303)
            ->withHeader('Location', '/?name=' . rawurlencode($name));
    } catch (InvalidArgumentException $exception) {
        return $render($response, '', $exception->getMessage(), 400);
    }
});

$app->run();
