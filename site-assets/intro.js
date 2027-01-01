// Terminal-style opening for the home page, plus the quiet glyph rain behind the hero.
// Plays once per session (theme-init.js decides), never under prefers-reduced-motion,
// and any key, click, touch or scroll skips it.
(function () {
  "use strict";

  var root = document.documentElement;
  var reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
  // Hebrew, Greek and Armenian (biblia.creio.eu) mixed with Rust syntax and binary.
  var GLYPHS = Array.from("אבגדהוזחטיכלמנסעפצקרשתΑΒΓΔΘΛΞΠΣΦΨΩԱԲԳԴԵԶ01{}<>;:&|!?#=+*/");
  var SCRAMBLE = "01{}<>;:&|!?#=+*/$%";
  var BG = "#070b15";

  function pick(list) {
    return list[Math.floor(Math.random() * list.length)];
  }

  // Sizes the canvas to its box and returns drawing metrics in CSS pixels.
  function prepare(canvas, cell) {
    var ratio = Math.min(window.devicePixelRatio || 1, 1.5);
    var width = canvas.clientWidth;
    var height = canvas.clientHeight;
    canvas.width = Math.round(width * ratio);
    canvas.height = Math.round(height * ratio);
    var ctx = canvas.getContext("2d");
    if (!ctx || !width || !height) return null;
    ctx.scale(ratio, ratio);
    ctx.font = "600 " + (cell - 4) + "px ui-monospace, Menlo, Consolas, monospace";
    ctx.textAlign = "center";
    ctx.textBaseline = "top";
    return { ctx: ctx, width: width, height: height, cell: cell, cols: Math.ceil(width / cell) };
  }

  function newDrops(view, spread) {
    var drops = [];
    for (var i = 0; i < view.cols; i += 1) {
      drops.push({
        row: -Math.random() * spread,
        speed: 0.45 + Math.random() * 0.75,
        drain: Math.random() * 0.4
      });
    }
    return drops;
  }

  /* ---------- Opening ---------- */

  var intro = document.querySelector("[data-intro]");
  var stopIntro = null;

  function playIntro() {
    if (!intro || stopIntro) return;
    root.classList.add("intro-on");
    intro.className = "intro is-live";

    var canvas = intro.querySelector("canvas");
    var lines = Array.from(intro.querySelectorAll("[data-intro-line]"));
    var command = intro.querySelector("[data-intro-command]");
    var name = intro.querySelector("[data-intro-name]");
    var commandText = command.getAttribute("data-intro-command");
    var nameText = name.getAttribute("data-intro-name");
    var view = prepare(canvas, window.innerWidth < 640 ? 18 : 22);
    var drops = view ? newDrops(view, view.height / view.cell) : [];
    var clock = 0;
    var last = 0;
    var rainDue = 0;
    var exitAt = 0;
    var frame = 0;
    var T = { type: 200, typed: 850, line: 190, name: 1950, resolved: 2850, exit: 3450, drain: 950 };

    if (view) {
      view.ctx.fillStyle = BG;
      view.ctx.fillRect(0, 0, view.width, view.height);
    }
    command.textContent = "";
    name.textContent = "";
    lines.forEach(function (line) { line.classList.remove("is-shown"); });

    function rain() {
      var ctx = view.ctx;
      ctx.fillStyle = "rgba(7, 11, 21, 0.11)";
      ctx.fillRect(0, 0, view.width, view.height);
      drops.forEach(function (drop, i) {
        var before = Math.floor(drop.row);
        drop.row += drop.speed;
        var row = Math.floor(drop.row);
        if (row !== before && row >= 0) {
          ctx.fillStyle = Math.random() < 0.06 ? "#ffad72" : "#b0f588";
          ctx.fillText(pick(GLYPHS), (i + 0.5) * view.cell, row * view.cell);
        }
        if (row * view.cell > view.height && Math.random() < 0.06) drop.row = -Math.random() * 12;
      });
    }

    // Each column falls away and uncovers the page behind it.
    function drain(progress) {
      var ctx = view.ctx;
      var tail = 7;
      drops.forEach(function (drop, i) {
        var local = Math.min(1, Math.max(0, (progress - drop.drain) / 0.6));
        if (!local) return;
        var y = local * local * (view.height + tail * view.cell);
        ctx.clearRect(i * view.cell, 0, view.cell, y);
        for (var k = 0; k < tail; k += 1) {
          ctx.globalAlpha = 1 - k / tail;
          ctx.fillStyle = k ? "#b0f588" : "#f1f5fb";
          ctx.fillText(pick(GLYPHS), (i + 0.5) * view.cell, y - (k + 1) * view.cell);
        }
        ctx.globalAlpha = 1;
      });
    }

    function paintText() {
      var typed = Math.min(1, Math.max(0, (clock - T.type) / (T.typed - T.type)));
      command.textContent = commandText.slice(0, Math.round(typed * commandText.length));
      lines.forEach(function (line, i) {
        line.classList.toggle("is-shown", clock > T.typed + 60 + i * T.line);
      });
      if (clock > T.name) {
        intro.classList.add("is-naming");
        var solved = Math.floor(((clock - T.name) / (T.resolved - T.name)) * (nameText.length + 1));
        name.textContent = Array.from(nameText, function (ch, i) {
          return i < solved ? ch : pick(SCRAMBLE);
        }).join("");
        intro.classList.toggle("is-solved", solved >= nameText.length);
      }
    }

    function finish() {
      cancelAnimationFrame(frame);
      root.classList.remove("intro-on");
      intro.className = "intro";
      ["pointerdown", "keydown", "wheel", "touchmove"].forEach(function (type) {
        window.removeEventListener(type, leave);
      });
      document.removeEventListener("visibilitychange", finish);
      window.removeEventListener("resize", finish);
      stopIntro = null;
    }

    function leave() {
      if (exitAt) return;
      exitAt = clock;
      intro.classList.add("is-leaving");
      if (!view) finish();
    }

    function tick(now) {
      var step = last ? Math.min(now - last, 100) : 0;
      last = now;
      clock += step;
      if (!exitAt && clock >= T.exit) leave();
      if (exitAt) {
        var progress = (clock - exitAt) / T.drain;
        if (progress >= 1 || !view) return finish();
        drain(progress);
      } else {
        rainDue -= step;
        if (view && rainDue <= 0) {
          rain();
          rainDue = 33;
        }
        paintText();
      }
      frame = requestAnimationFrame(tick);
    }

    ["pointerdown", "keydown", "wheel", "touchmove"].forEach(function (type) {
      window.addEventListener(type, leave, { passive: true });
    });
    document.addEventListener("visibilitychange", finish);
    window.addEventListener("resize", finish);
    stopIntro = finish;
    frame = requestAnimationFrame(tick);
  }

  if (root.classList.contains("intro-on")) playIntro();

  document.querySelectorAll("[data-intro-replay]").forEach(function (button) {
    button.addEventListener("click", function () {
      window.scrollTo({ top: 0, behavior: "instant" });
      playIntro();
    });
  });

  /* ---------- Hero rain ---------- */

  var heroCanvas = document.querySelector("[data-hero-rain]");
  if (!heroCanvas) return;

  var hero = null;
  var heroDrops = [];
  var heroTimer = 0;
  var heroSeen = false;
  var heroWidth = 0;

  function heroStep() {
    var ctx = hero.ctx;
    ctx.globalCompositeOperation = "destination-out";
    ctx.fillStyle = "rgba(0, 0, 0, 0.07)";
    ctx.fillRect(0, 0, hero.width, hero.height);
    ctx.globalCompositeOperation = "source-over";
    ctx.fillStyle = hero.color;
    heroDrops.forEach(function (drop, i) {
      drop.row += drop.speed;
      if (drop.row >= 0) ctx.fillText(pick(GLYPHS), (i + 0.5) * hero.cell, Math.floor(drop.row) * hero.cell);
      if (drop.row * hero.cell > hero.height) drop.row = -Math.random() * 30;
    });
  }

  function heroReset() {
    hero = prepare(heroCanvas, 22);
    if (!hero) return;
    hero.color = getComputedStyle(heroCanvas).color;
    heroDrops = newDrops(hero, 40);
    for (var i = 0; i < 70; i += 1) heroStep();
  }

  function heroSync() {
    var run = hero && heroSeen && !document.hidden && !reduced.matches;
    if (run && !heroTimer) heroTimer = setInterval(heroStep, 90);
    if (!run && heroTimer) {
      clearInterval(heroTimer);
      heroTimer = 0;
    }
  }

  new ResizeObserver(function () {
    if (heroCanvas.clientWidth === heroWidth) return;
    heroWidth = heroCanvas.clientWidth;
    heroReset();
    heroSync();
  }).observe(heroCanvas);
  new IntersectionObserver(function (entries) {
    heroSeen = entries[entries.length - 1].isIntersecting;
    heroSync();
  }).observe(heroCanvas);
  document.addEventListener("visibilitychange", heroSync);
  reduced.addEventListener("change", heroSync);
  window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", heroReset);
  var schemeMeta = document.querySelector('meta[name="color-scheme"]');
  if (schemeMeta) new MutationObserver(heroReset).observe(schemeMeta, { attributes: true });
})();
