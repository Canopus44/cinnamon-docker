(function () {
  var key = "cinnamon-docker.landing-theme";
  var root = document.documentElement;
  var button = document.getElementById("theme-toggle");
  var label = document.getElementById("theme-label");
  if (!button || !label) return;

  var media = window.matchMedia ? window.matchMedia("(prefers-color-scheme: light)") : null;

  function storedTheme() {
    try {
      var value = localStorage.getItem(key);
      return value === "light" || value === "dark" ? value : null;
    } catch (error) {
      return null;
    }
  }

  function currentTheme() {
    return root.dataset.theme === "light" ? "light" : "dark";
  }

  function apply(theme, persist) {
    root.dataset.theme = theme;
    label.textContent = theme === "light" ? "Tema claro" : "Tema oscuro";
    button.setAttribute(
      "aria-label",
      theme === "light" ? "Tema claro. Cambiar a tema oscuro" : "Tema oscuro. Cambiar a tema claro"
    );
    if (persist) {
      try {
        localStorage.setItem(key, theme);
      } catch (error) {
        // Sin almacenamiento disponible el tema sigue cambiando en esta vista.
      }
    }
    var meta = document.querySelector('meta[name="theme-color"]');
    if (meta) meta.setAttribute("content", theme === "light" ? "#F5F6F8" : "#0E1116");
  }

  apply(currentTheme(), false);

  button.addEventListener("click", function () {
    apply(currentTheme() === "light" ? "dark" : "light", true);
  });

  if (media) {
    var onSystemChange = function (event) {
      if (!storedTheme()) apply(event.matches ? "light" : "dark", false);
    };
    if (media.addEventListener) media.addEventListener("change", onSystemChange);
    else if (media.addListener) media.addListener(onSystemChange);
  }
})();
