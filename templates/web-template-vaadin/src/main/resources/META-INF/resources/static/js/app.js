(() => {
  const root = document.documentElement;

  const storedTheme = () => {
    try {
      const value = localStorage.getItem("theme");
      return value === "light" || value === "dark" ? value : null;
    } catch (_) {
      return null;
    }
  };

  const systemTheme = () =>
    window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";

  let theme = storedTheme() ?? systemTheme();

  // Only write when the value actually changes: Flow renders the view after this
  // script runs, and the observer below re-syncs whenever the outlet updates.
  const setText = (element, text) => {
    if (element && element.textContent !== text) {
      element.textContent = text;
    }
  };

  const setAttr = (element, name, value) => {
    if (element && element.getAttribute(name) !== value) {
      element.setAttribute(name, value);
    }
  };

  const applyTheme = (next) => {
    theme = next;
    if (root.dataset.theme !== next) {
      root.dataset.theme = next;
    }

    const icon = document.querySelector("[data-theme-icon]");
    const label = document.querySelector("[data-theme-label]");
    const toggle = document.querySelector("[data-theme-toggle]");

    setText(icon, next === "dark" ? "☀" : "☾");
    setText(label, next === "dark" ? "Light" : "Dark");

    if (toggle) {
      const action = next === "dark" ? "light" : "dark";
      setAttr(toggle, "aria-label", `Switch to ${action} theme`);
      setAttr(toggle, "aria-pressed", String(next === "dark"));
    }
  };

  const updateCount = () => {
    const input = document.querySelector("#name");
    const hint = document.querySelector("[data-name-hint]");
    if (!input || !hint) return;

    const max = Number(input.getAttribute("maxlength")) || 60;
    const used = Array.from(input.value).length;
    setText(hint, `${used} / ${max}`);

    const atLimit = used >= max;
    if (hint.classList.contains("is-limit") !== atLimit) {
      hint.classList.toggle("is-limit", atLimit);
    }
  };

  const sync = () => {
    applyTheme(theme);
    updateCount();
  };

  applyTheme(theme);

  document.addEventListener("click", (event) => {
    const target =
      event.target instanceof Element ? event.target.closest("[data-theme-toggle]") : null;
    if (!target) return;

    const next = theme === "dark" ? "light" : "dark";
    try {
      localStorage.setItem("theme", next);
    } catch (_) {
      // Private mode can reject storage; the toggle still works for this visit.
    }
    applyTheme(next);
  });

  document.addEventListener("input", (event) => {
    if (event.target instanceof HTMLInputElement && event.target.id === "name") {
      updateCount();
    }
  });

  const observeOutlet = () => {
    sync();

    const outlet = document.getElementById("outlet");
    const target = outlet || document.body;
    if (target && typeof MutationObserver !== "undefined") {
      new MutationObserver(sync).observe(target, { childList: true, subtree: true });
    }
  };

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", observeOutlet, { once: true });
  } else {
    observeOutlet();
  }
})();
