try {
  var s = localStorage.getItem("venelouis-color-scheme");
  if (s === "light" || s === "dark") {
    var m = document.querySelector('meta[name="color-scheme"]');
    if (m) m.content = s;
  }
} catch (e) {}

// Show the home-page opening once per session, before first paint so the page never flashes.
(function () {
  if (!/^\/(en\/)?(index\.html)?$/.test(location.pathname) || location.hash) return;
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  try {
    if (sessionStorage.getItem("venelouis-intro")) return;
    sessionStorage.setItem("venelouis-intro", "1");
  } catch (e) {}
  document.documentElement.classList.add("intro-on");
})();
