<?php

namespace app\controller;

use InvalidArgumentException;
use support\Request;
use support\Response;

class IndexController
{
    public function index(Request $request): Response
    {
        $rawName = $request->get('name');
        $name = '';
        $error = null;
        if ($rawName !== null) {
            if (!is_string($rawName)) {
                $error = 'Please enter a name.';
            } elseif (trim($rawName) !== '') {
                try {
                    $name = self::validateName($rawName);
                } catch (InvalidArgumentException $exception) {
                    $error = $exception->getMessage();
                }
            }
        }

        return $this->renderPage($name, $error, $error === null ? 200 : 400);
    }

    public function greet(Request $request): Response
    {
        try {
            $name = self::validateName($request->post('name'));
            return redirect('/?name=' . rawurlencode($name), 303);
        } catch (InvalidArgumentException $exception) {
            return $this->renderPage('', $exception->getMessage(), 400);
        }
    }

    public function health(Request $request): Response
    {
        return json(['status' => 'ok']);
    }

    private function renderPage(string $name, ?string $error, int $status): Response
    {
        $response = view('index/index', [
            'host' => gethostname() ?: 'webman',
            'name' => $name,
            'displayName' => $name === '' ? 'world' : $name,
            'hasName' => $name !== '',
            'hasError' => $error !== null,
            'error' => $error ?? '',
        ]);

        return $response
            ->withStatus($status)
            ->withHeader('Content-Type', 'text/html; charset=utf-8');
    }

    private static function validateName(mixed $rawName): string
    {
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
    }
}
