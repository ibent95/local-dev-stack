<?php

declare(strict_types=1);

namespace App\Commands;

use App\Shared\Paths;

/**
 * Scaffold controllers, services, repositories, models, requests, responses,
 * middlewares, enums or a connected module under src/.
 *
 * Existing files are never overwritten: the command fails before writing
 * anything if any target already exists.
 */
final class Make
{
    private const KINDS = [
        'controller', 'service', 'repository', 'model', 'request', 'response',
        'middleware', 'enum', 'module',
    ];

    private const RESERVED = [
        'abstract', 'and', 'array', 'as', 'bool', 'break', 'callable', 'case', 'catch',
        'class', 'clone', 'const', 'continue', 'declare', 'default', 'die', 'do', 'echo',
        'else', 'elseif', 'empty', 'enddeclare', 'endfor', 'endforeach', 'endif', 'endswitch',
        'endwhile', 'enum', 'eval', 'exit', 'extends', 'false', 'final', 'finally', 'float',
        'fn', 'for', 'foreach', 'function', 'global', 'goto', 'if', 'implements', 'include',
        'include_once', 'instanceof', 'insteadof', 'int', 'interface', 'isset', 'iterable',
        'list', 'match', 'mixed', 'namespace', 'never', 'new', 'null', 'object', 'or', 'parent',
        'print', 'private', 'protected', 'public', 'readonly', 'require', 'require_once',
        'return', 'self', 'static', 'string', 'switch', 'throw', 'trait', 'true', 'try',
        'unset', 'use', 'var', 'void', 'while', 'xor', 'yield',
    ];

    private function __construct()
    {
    }

    private static function pascal(string $name): string
    {
        return implode('', array_map(static fn (string $part): string => ucfirst($part), explode('_', $name)));
    }

    private static function normalizeName(string $raw): string
    {
        $name = strtolower(str_replace('-', '_', trim($raw)));
        if ($name === '' || preg_match('/^[a-z][a-z0-9_]*$/', $name) !== 1) {
            throw new \RuntimeException("name must start with a lowercase letter and use lowercase letters, digits, '_' or '-'");
        }
        if (str_contains($name, '__') || str_ends_with($name, '_')) {
            throw new \RuntimeException('name must not contain empty parts');
        }
        if (in_array(strtolower(self::pascal($name)), self::RESERVED, true)) {
            throw new \RuntimeException('name "' . $name . '" is a PHP reserved word');
        }
        return $name;
    }

    /** @return array<string, string> path relative to project root => file content */
    private static function filesFor(string $kind, string $name): array
    {
        $title = self::pascal($name);
        $replacements = ['__TITLE__' => $title, '__NAME__' => $name];
        $render = static fn (string $template): string => str_replace(
            array_keys($replacements),
            array_values($replacements),
            $template
        );

        $controller = <<<'PHP'
<?php

declare(strict_types=1);

namespace App\Controllers;

use App\Shared\Request;

/** Generated __TITLE__ handler. Register it in bootstrap/Routes.php. */
final class __TITLE__
{
    /** @return array{0: int, 1: array<string, mixed>, 2: string} */
    public static function index(Request $request): array
    {
        return [200, ['Content-Type' => 'text/html; charset=utf-8'], '<h1>__TITLE__</h1>'];
    }
}
PHP;

        $model = <<<'PHP'
<?php

declare(strict_types=1);

namespace App\Models;

/** Data model for __NAME__. Add fields for your table. */
final class __TITLE__
{
    public function __construct(
        public readonly int $id,
        public readonly string $name,
    ) {
    }
}
PHP;

        $moduleModel = <<<'PHP'
<?php

declare(strict_types=1);

namespace App\Models;

/** Data model for __NAME__. Add fields for your table. */
final class __TITLE__
{
    public function __construct(
        public readonly int $id,
        public readonly string $name,
        public readonly string $internalCode = 'private',
    ) {
    }
}
PHP;

        $request = <<<'PHP'
<?php

declare(strict_types=1);

namespace App\Requests;

/** Accepted input fields for __NAME__. */
final class __TITLE__Request
{
    public string $name = '';
}
PHP;

        $response = <<<'PHP'
<?php

declare(strict_types=1);

namespace App\Responses;

/** Approved output fields for __NAME__. */
final class __TITLE__Response
{
    public function __construct(
        public readonly int $id,
        public readonly string $name,
    ) {
    }
}
PHP;

        $repository = <<<'PHP'
<?php

declare(strict_types=1);

namespace App\Repositories;

/** Data access for __NAME__. */
final class __TITLE__Repository
{
    /** Provides data access for __NAME__. */
}
PHP;

        $moduleRepository = <<<'PHP'
<?php

declare(strict_types=1);

namespace App\Repositories;

use App\Models\__TITLE__;

/** Data access for __NAME__. Replace find() with a real query. */
final class __TITLE__Repository
{
    public function find(int $itemId): ?__TITLE__
    {
        return new __TITLE__($itemId, 'Example');
    }
}
PHP;

        $service = <<<'PHP'
<?php

declare(strict_types=1);

namespace App\Services;

/** Business rules for __NAME__. */
final class __TITLE__Service
{
    /** Holds the business rules for __NAME__. */
}
PHP;

        $moduleService = <<<'PHP'
<?php

declare(strict_types=1);

namespace App\Services;

use App\Models\__TITLE__;
use App\Repositories\__TITLE__Repository;

/** Holds the business rules for __NAME__. */
final class __TITLE__Service
{
    private __TITLE__Repository $repository;

    public function __construct()
    {
        $this->repository = new __TITLE__Repository();
    }

    public function find(int $itemId): ?__TITLE__
    {
        return $this->repository->find($itemId);
    }
}
PHP;

        $moduleController = <<<'PHP'
<?php

declare(strict_types=1);

namespace App\Controllers;

use App\Bootstrap\Kernel;
use App\Responses\__TITLE__Response;
use App\Services\__TITLE__Service;
use App\Shared\Request;
use App\Shared\Utility;

/** Generated __TITLE__ handler. Register GET /__NAME__ in bootstrap/Routes.php. */
final class __TITLE__
{
    /** @return array{0: int, 1: array<string, mixed>, 2: string} */
    public static function show(Kernel $services, Request $request): array
    {
        $item = (new __TITLE__Service())->find(1);
        if ($item === null) {
            return Utility::get()->send(Utility::get()->error(404, 'record not found'));
        }
        return Utility::get()->send(Utility::get()->ok(new __TITLE__Response($item->id, $item->name)));
    }
}
PHP;

        $middleware = <<<'PHP'
<?php

declare(strict_types=1);

namespace App\Middlewares;

use App\Shared\Request;

/** Generated middleware for __NAME__. Wrap dispatch with it in bootstrap/Routes.php. */
final class __TITLE__
{
    /**
     * @param callable(Request): array{0: int, 1: array<string, mixed>, 2: string} $next
     * @return array{0: int, 1: array<string, mixed>, 2: string}
     */
    public static function handle(Request $request, callable $next): array
    {
        return $next($request);
    }
}
PHP;

        $enum = <<<'PHP'
<?php

declare(strict_types=1);

namespace App\Enums;

/** __TITLE__ values. */
final class __TITLE__
{
    public const PENDING = 'pending';
    public const ACTIVE = 'active';
}
PHP;

        $files = match ($kind) {
            'controller' => ["src/Controllers/{$title}.php" => $controller],
            'service' => ["src/Services/{$title}Service.php" => $service],
            'repository' => ["src/Repositories/{$title}Repository.php" => $repository],
            'model' => ["src/Models/{$title}.php" => $model],
            'request' => ["src/Requests/{$title}Request.php" => $request],
            'response' => ["src/Responses/{$title}Response.php" => $response],
            'middleware' => ["src/Middlewares/{$title}.php" => $middleware],
            'enum' => ["src/Enums/{$title}.php" => $enum],
            'module' => [
                "src/Models/{$title}.php" => $moduleModel,
                "src/Requests/{$title}Request.php" => $request,
                "src/Responses/{$title}Response.php" => $response,
                "src/Repositories/{$title}Repository.php" => $moduleRepository,
                "src/Services/{$title}Service.php" => $moduleService,
                "src/Controllers/{$title}.php" => $moduleController,
            ],
            default => throw new \RuntimeException('unknown generator "' . $kind . '"'),
        };

        $rendered = [];
        foreach ($files as $path => $template) {
            $rendered[$path] = str_replace("\r\n", "\n", $render($template)) . "\n";
        }
        return $rendered;
    }

    /** Handle `php cli.php make <kind> <name>`. */
    public static function run(array $args): void
    {
        if (count($args) !== 2 || !in_array(strtolower($args[0]), self::KINDS, true)) {
            throw new \RuntimeException(
                'usage: php cli.php make <' . implode('|', self::KINDS) . '> <name>'
            );
        }
        $kind = strtolower($args[0]);
        $name = self::normalizeName($args[1]);
        $files = self::filesFor($kind, $name);
        foreach (array_keys($files) as $path) {
            if (file_exists(Paths::root() . '/' . $path)) {
                throw new \RuntimeException($path . ' already exists; nothing was generated');
            }
        }
        foreach ($files as $path => $content) {
            $target = Paths::root() . '/' . $path;
            $directory = dirname($target);
            if (!is_dir($directory) && !@mkdir($directory, 0775, true) && !is_dir($directory)) {
                throw new \RuntimeException('cannot create directory: ' . $directory);
            }
            $windowsContent = str_replace("\n", "\r\n", $content);
            if (file_put_contents($target, $windowsContent) === false) {
                throw new \RuntimeException('cannot write ' . $path);
            }
            echo 'created ' . $path . "\n";
        }
    }
}
