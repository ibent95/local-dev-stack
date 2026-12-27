<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>web-template-beego · web starter</title>
  <meta name="description" content="A minimal Go Beego starter: one controller, one view template, one stylesheet and a little vanilla JavaScript.">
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
        <span class="brand-mark" aria-hidden="true">Be</span>
        <span class="brand-name">web-template-beego</span>
      </a>
      <button class="theme-toggle" type="button" data-theme-toggle aria-label="Switch theme">
        <span class="theme-toggle__icon" data-theme-icon aria-hidden="true">◐</span>
        <span class="theme-toggle__label" data-theme-label>Theme</span>
      </button>
    </div>
  </header>

  <main id="main" class="shell">
    <section class="hero" aria-labelledby="hero-title">
      <p class="eyebrow">Go · Beego · Go templates</p>
      <h1 id="hero-title">Hello, <span class="accent">Beego</span>.</h1>
      <p class="lede">
        A deliberately small Go web starter: one Beego controller renders this
        page with Go templates, one stylesheet gives it shape, and a little
        vanilla JavaScript adds the polish.
      </p>
      <div class="hero-actions">
        <a class="button" href="/health">Health check</a>
        <a class="button button--ghost" href="/static/css/style.css">Stylesheet</a>
      </div>
    </section>

    <section class="panel" aria-labelledby="panel-title">
      <div class="panel-head">
        <div>
          <p class="eyebrow">Page</p>
          <h2 id="panel-title">Served by Beego</h2>
        </div>
        <code class="pill">GET /</code>
      </div>
      <p class="panel-copy">
        This page is rendered on the server by a Beego controller. The host
        comes from the container, and the stylesheet is served from
        <code>/static</code>.
      </p>
      <dl class="facts">
        <div>
          <dt>Host</dt>
          <dd><code>{{.Host}}</code></dd>
        </div>
        <div>
          <dt>Framework</dt>
          <dd>Beego · Go templates</dd>
        </div>
        <div>
          <dt>Stylesheet</dt>
          <dd><code>/static/css/style.css</code></dd>
        </div>
      </dl>
    </section>

    <section class="grid" aria-label="What this baseline demonstrates">
      <article class="card">
        <span class="card-icon" aria-hidden="true">{ }</span>
        <h2>Controller</h2>
        <p>
          The home controller renders <code>views/index.tpl</code> and passes
          the host to the view.
        </p>
      </article>
      <article class="card">
        <span class="card-icon" aria-hidden="true">#</span>
        <h2>CSS</h2>
        <p>
          <code>static/css/style.css</code> is served from <code>/static</code>.
          Edit it and reload the page.
        </p>
      </article>
      <article class="card">
        <span class="card-icon" aria-hidden="true">JS</span>
        <h2>Vanilla JS</h2>
        <p>
          A persisted theme toggle: progressive enhancement with no framework
          and no bundler.
        </p>
      </article>
    </section>
  </main>

  <footer class="site-footer">
    <div class="shell footer-inner">
      <p>Served by <code>{{.Host}}</code></p>
      <p><a href="/health">/health</a> <span aria-hidden="true">·</span> Beego</p>
    </div>
  </footer>

  <script src="/static/js/app.js" defer></script>
</body>
</html>
