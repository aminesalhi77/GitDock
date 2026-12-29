(function () {
  var t = null;
  var a = null;
  try {
    t = localStorage.getItem("gitdock.theme");
    a = localStorage.getItem("gitdock.accent");
  } catch (e) { /* private mode */ }
  var dark =
    t === "dark" ||
    ((t === null || t === "system") &&
      window.matchMedia("(prefers-color-scheme: dark)").matches);
  if (t === "light") dark = false;
  document.documentElement.setAttribute("data-theme", dark ? "dark" : "light");
  var accents = ["terracotta", "ocean", "forest", "amber", "violet", "slate", "system"];
  if (!a || accents.indexOf(a) === -1) a = "terracotta";
  document.documentElement.setAttribute("data-accent", a);
})();
