<?php

namespace app\controller;

use support\Request;

class IndexController
{
    public function index(Request $request)
    {
        $host = gethostname() ?: 'webman';
        return <<<HTML
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>web-template-webman</title>
  <style>body{font:16px/1.6 system-ui,sans-serif;max-width:40rem;margin:4rem auto;padding:0 1rem}</style>
</head>
<body>
  <h1>web-template-webman</h1>
  <p>Hello from a Webman server-rendered page.</p>
  <p>Host: <code>{$host}</code></p>
</body>
</html>
HTML;
    }

    public function health(Request $request)
    {
        return json(['status' => 'ok']);
    }
}