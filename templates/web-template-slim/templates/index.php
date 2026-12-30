<?php
/**
 * Slim web starter page.
 *
 * @var callable(string|null): string $e
 * @var string $host
 * @var string $name
 * @var string $displayName
 * @var bool $hasName
 * @var bool $hasError
 * @var string $errorText
 */
?>
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>web-template-slim &middot; web starter</title>
  <meta name="description" content="A minimal Slim starter: PHP micro-framework, plain PHP view, external stylesheet and vanilla JavaScript.">
  <link rel="icon" href="/static/favicon.svg" type="image/svg+xml">
  <link rel="stylesheet" href="/static/css/style.css">
  <script>
    // Apply a saved theme before first paint so there is no flash.
    try {
      const theme = localStorage.getItem("theme");
      if (theme === "light" || theme === "dark") {
        document.documentElement.dataset.theme = theme;
      }
    } catch (_) {}
  </script>
</head>
<body>
  <a class="skip-link" href="#main">Skip to content</a>

  <header class="site-header">
    <div class="shell header-inner">
      <a class="brand" href="/">
        <span class="brand-mark" aria-hidden="true">SL</span>
        <span class="brand-name">web-template-slim</span>
      </a>
      <button class="theme-toggle" type="button" data-theme-toggle aria-label="Switch theme">
        <span class="theme-toggle__icon" data-theme-icon aria-hidden="true">&#9680;</span>
        <span class="theme-toggle__label" data-theme-label>Theme</span>
      </button>
    </div>
  </header>

  <main id="main" class="shell">
    <section class="hero" aria-labelledby="hero-title">
      <p class="eyebrow">Slim &middot; PSR-7 &middot; PHP</p>
      <h1 id="hero-title">
        Hello, <span class="accent"><?= $e($displayName) ?></span>.
      </h1>
      <p class="lede">
        A deliberately small Slim web starter: one micro-framework front
        controller renders this page through a plain PHP view, static files
        live under <code>public/static</code>, and a little vanilla JavaScript
        adds the polish.
      </p>
      <div class="hero-actions">
        <a class="button" href="#controller">Try the controller</a>
        <a class="button button--ghost" href="/health">Health check</a>
      </div>
    </section>

    <section id="controller" class="panel" aria-labelledby="controller-title">
      <div class="panel-head">
        <div>
          <p class="eyebrow">Backend</p>
          <h2 id="controller-title">A controller round trip</h2>
        </div>
        <code class="pill">POST /greet</code>
      </div>
      <p class="panel-copy">
        Submit a name. The route validates it, and redirects back to this page
        with the query string (Post/Redirect/Get), so a refresh is safe. Nothing
        is stored.
      </p>

      <form class="greet-form" method="post" action="/greet">
        <div class="field">
          <label for="name">
            Your name
            <span class="hint" data-name-hint>max 60</span>
          </label>
          <div class="field-row">
            <input id="name" name="name" type="text" value="<?= $e($name) ?>"
                   maxlength="60" autocomplete="name"
                   placeholder="Ada Lovelace" required>
            <button class="button" type="submit">Say hello</button>
          </div>
        </div>
      </form>

      <?php if ($hasName): ?>
      <p class="result" role="status">
        The route received <strong><?= $e($name) ?></strong> and redirected back
        here with the query string, so a refresh repeats it safely.
      </p>
      <?php endif; ?>
      <?php if ($hasError): ?>
      <p class="result result--error" role="alert"><?= $e($errorText) ?></p>
      <?php endif; ?>
    </section>

    <section class="grid" aria-label="What this baseline demonstrates">
      <article class="card">
        <span class="card-icon" aria-hidden="true">&#123; &#125;</span>
        <h2>Router</h2>
        <p>
          <code>public/index.php</code> maps <code>/</code>,
          <code>POST /greet</code> and <code>/health</code>; a plain PHP view
          renders <code>templates/index.php</code>.
        </p>
      </article>
      <article class="card">
        <span class="card-icon" aria-hidden="true">#</span>
        <h2>CSS</h2>
        <p>
          <code>public/static/css/style.css</code> is served from
          <code>/static</code>. Edit it and reload the page.
        </p>
      </article>
      <article class="card">
        <span class="card-icon" aria-hidden="true">JS</span>
        <h2>Vanilla JS</h2>
        <p>
          A persisted theme toggle and a live character counter: progressive
          enhancement with no framework and no bundler.
        </p>
      </article>
    </section>
  </main>

  <footer class="site-footer">
    <div class="shell footer-inner">
      <p>Served by <code><?= $e($host) ?></code></p>
      <p><a href="/health">/health</a> <span aria-hidden="true">&middot;</span> Slim</p>
    </div>
  </footer>

  <script src="/static/js/app.js" defer></script>
</body>
</html>
