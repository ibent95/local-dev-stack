(() => {
  const root = document.documentElement;
  const toggle = document.querySelector("[data-theme-toggle]");
  const icon = document.querySelector("[data-theme-icon]");
  const label = document.querySelector("[data-theme-label]");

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

  const applyTheme = (next) => {
    theme = next;
    root.dataset.theme = next;

    if (icon) {
      icon.textContent = next === "dark" ? "☀" : "☾";
    }
    if (label) {
      label.textContent = next === "dark" ? "Light" : "Dark";
    }
    if (toggle) {
      const action = next === "dark" ? "light" : "dark";
      toggle.setAttribute("aria-label", `Switch to ${action} theme`);
      toggle.setAttribute("aria-pressed", String(next === "dark"));
    }
  };

  applyTheme(theme);

  toggle?.addEventListener("click", () => {
    const next = theme === "dark" ? "light" : "dark";
    try {
      localStorage.setItem("theme", next);
    } catch (_) {
      // Private mode can reject storage; the toggle still works for this visit.
    }
    applyTheme(next);
  });
})();
