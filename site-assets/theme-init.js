try {
  var s = localStorage.getItem("venelouis-color-scheme");
  if (s === "light" || s === "dark") {
    var m = document.querySelector('meta[name="color-scheme"]');
    if (m) m.content = s;
  }
} catch (e) {}

// Boot screen on the home page, once per session. Decided before first paint so the page
// never flashes; retro.js records the visit when the visitor actually enters.
(function () {
  if (!/^\/(en\/)?(index\.html)?$/.test(location.pathname) || location.hash) return;
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  try {
    if (sessionStorage.getItem("venelouis-intro")) return;
  } catch (e) {}
  document.documentElement.classList.add("intro-on");
})();
