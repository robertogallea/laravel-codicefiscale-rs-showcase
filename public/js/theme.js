// Theme: Light, Dark or System, remembered in the browser. This file loads
// before the stylesheet, so the page never flashes the wrong theme.
(function () {
  var query = window.matchMedia('(prefers-color-scheme: dark)');

  function stored() {
    try {
      var value = localStorage.getItem('theme');
      return value === 'light' || value === 'dark' ? value : 'system';
    } catch (e) {
      return 'system';
    }
  }

  function apply(theme) {
    var dark = theme === 'dark' || (theme === 'system' && query.matches);
    document.documentElement.classList.toggle('dark', dark);
  }

  apply(stored());
  query.addEventListener('change', function () {
    apply(stored());
  });

  // The theme menu's Alpine component.
  window.themeMenu = function () {
    return {
      open: false,
      theme: stored(),
      choose: function (theme) {
        this.theme = theme;
        this.open = false;
        try {
          if (theme === 'system') {
            localStorage.removeItem('theme');
          } else {
            localStorage.setItem('theme', theme);
          }
        } catch (e) {}
        apply(theme);
      },
    };
  };
})();
