// Retro-computer layer: boot screen, glyph rain, pixel portrait, terminal and small effects.
// Everything is an enhancement: without this file, or with prefers-reduced-motion, the page
// is complete and still. The boot screen can always be replayed on request.
(function () {
  "use strict";

  var root = document.documentElement;
  var reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
  // Hebrew, Greek and Armenian (biblia.creio.eu) mixed with Rust syntax and binary.
  var GLYPHS = Array.from("אבגדהוזחטיכלמנסעפצקרשתΑΒΓΔΘΛΞΠΣΦΨΩԱԲԳԴԵԶ01{}<>;:&|!?#=+*/");
  var SCRAMBLE = "01{}<>;:&|!?#=+*/$%";
  var BG = "#070b15";
  var LIME = "#b0f588";

  function pick(list) {
    return list[Math.floor(Math.random() * list.length)];
  }

  function $$(selector, scope) {
    return Array.from((scope || document).querySelectorAll(selector));
  }

  /* ---------- Pixel portrait ---------- */

  var photo = document.querySelector("[data-portrait]");
  var small = document.createElement("canvas");

  // Draws the portrait with `blocks` pixels per side; `phosphor` (0..1) tints it green.
  function drawPhoto(canvas, blocks, phosphor) {
    if (!photo || !photo.complete || !photo.naturalWidth) return;
    var ctx = canvas.getContext("2d");
    var size = canvas.width;
    small.width = small.height = blocks;
    small.getContext("2d").drawImage(photo, 0, 0, blocks, blocks);
    ctx.imageSmoothingEnabled = blocks >= size;
    ctx.globalCompositeOperation = "source-over";
    ctx.drawImage(blocks >= size ? photo : small, 0, 0, size, size);
    if (phosphor > 0) {
      ctx.globalAlpha = phosphor;
      ctx.globalCompositeOperation = "multiply";
      ctx.fillStyle = LIME;
      ctx.fillRect(0, 0, size, size);
      ctx.globalCompositeOperation = "color";
      ctx.fillRect(0, 0, size, size);
      ctx.globalAlpha = 1;
      ctx.globalCompositeOperation = "source-over";
    }
  }

  var STAGES = [6, 9, 12, 16, 24, 32, 48, 72, 320];

  function decodePhoto() {
    var overlay = document.querySelector("[data-portrait-fx]");
    if (!overlay || overlay.dataset.busy) return;
    overlay.dataset.busy = "1";
    var i = 0;
    var timer = setInterval(function () {
      if (i >= STAGES.length - 1) {
        clearInterval(timer);
        overlay.classList.remove("is-on");
        delete overlay.dataset.busy;
        return;
      }
      drawPhoto(overlay, STAGES[i], 1 - i / STAGES.length);
      overlay.classList.add("is-on");
      i += 1;
    }, 95);
  }

  /* ---------- Glyph rain ---------- */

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

  /* ---------- Boot screen ---------- */

  var intro = document.querySelector("[data-intro]");
  var playing = false;
  // Milliseconds: each boot line, then the title screen, then automatic entry.
  var BOOT = { first: 350, line: 330, bar: 2100, title: 3100, solved: 4100, enter: 9500, drain: 950 };

  function playIntro() {
    if (!intro || playing) return;
    playing = true;
    root.classList.add("intro-on");
    intro.className = "intro is-live";

    var canvas = intro.querySelector("[data-intro-rain]");
    var bootPhoto = intro.querySelector("[data-boot-photo]");
    var titlePhoto = intro.querySelector("[data-title-photo]");
    var lines = $$("[data-boot-line]", intro);
    var counts = $$("[data-boot-count]", intro);
    var bar = $$("[data-boot-bar] i", intro);
    var name = intro.querySelector("[data-intro-name]");
    var nameText = name.getAttribute("data-intro-name");
    var view = null;
    var drops = [];
    var clock = 0;
    var last = 0;
    var rainDue = 0;
    var exitAt = 0;
    var frame = 0;
    var photoStage = "";

    function setup() {
      view = prepare(canvas, window.innerWidth < 640 ? 18 : 22);
      if (!view) return;
      drops = newDrops(view, view.height / view.cell);
      view.ctx.fillStyle = BG;
      view.ctx.fillRect(0, 0, view.width, view.height);
    }

    function rain() {
      var ctx = view.ctx;
      ctx.fillStyle = "rgba(7, 11, 21, 0.11)";
      ctx.fillRect(0, 0, view.width, view.height);
      drops.forEach(function (drop, i) {
        var before = Math.floor(drop.row);
        drop.row += drop.speed;
        var row = Math.floor(drop.row);
        if (row !== before && row >= 0) {
          ctx.fillStyle = Math.random() < 0.06 ? "#ffad72" : LIME;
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
          ctx.fillStyle = k ? LIME : "#f1f5fb";
          ctx.fillText(pick(GLYPHS), (i + 0.5) * view.cell, y - (k + 1) * view.cell);
        }
        ctx.globalAlpha = 1;
      });
    }

    function photoAt(canvasEl, progress, tint) {
      var index = Math.min(STAGES.length - 1, Math.floor(progress * STAGES.length));
      var key = canvasEl.className + index;
      if (key === photoStage || !photo || !photo.complete) return;
      photoStage = key;
      drawPhoto(canvasEl, STAGES[index], tint ? 1 : 1 - index / (STAGES.length - 1));
    }

    function paintBoot() {
      lines.forEach(function (line, i) {
        line.classList.toggle("is-shown", clock > BOOT.first + i * BOOT.line);
      });
      counts.forEach(function (el) {
        var start = BOOT.first + lines.indexOf(el.closest("[data-boot-line]")) * BOOT.line;
        var part = Math.min(1, Math.max(0, (clock - start) / 600));
        el.textContent = String(Math.round(part * Number(el.getAttribute("data-boot-count"))));
      });
      var filled = ((clock - BOOT.bar) / (BOOT.title - BOOT.bar - 120)) * bar.length;
      bar.forEach(function (cell, i) { cell.classList.toggle("is-full", i < filled); });
      photoAt(bootPhoto, Math.min(0.75, clock / 3400), true);
    }

    function paintTitle() {
      intro.classList.add("is-title");
      var part = (clock - BOOT.title) / (BOOT.solved - BOOT.title);
      var solved = Math.floor(part * (nameText.length + 1));
      name.textContent = Array.from(nameText, function (ch, i) {
        return i < solved ? ch : pick(SCRAMBLE);
      }).join("");
      intro.classList.toggle("is-solved", solved >= nameText.length);
      photoAt(titlePhoto, Math.min(1, Math.max(0, part)), false);
    }

    function finish() {
      cancelAnimationFrame(frame);
      root.classList.remove("intro-on");
      intro.className = "intro";
      ["click", "wheel", "touchmove"].forEach(function (type) {
        window.removeEventListener(type, leave);
      });
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("resize", setup);
      playing = false;
    }

    function leave() {
      if (exitAt) return;
      try {
        sessionStorage.setItem("venelouis-intro", "1");
      } catch (e) {}
      exitAt = clock || 1;
      window.removeEventListener("resize", setup);
      intro.classList.add("is-leaving");
      setTimeout(decodePhoto, 500);
    }

    function onKey(event) {
      if (event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
      if (!exitAt && (event.key === "Enter" || event.key === " ")) event.preventDefault();
      leave();
    }

    function tick(now) {
      var step = last ? Math.min(now - last, 100) : 0;
      last = now;
      clock += step;
      if (!exitAt && clock >= BOOT.enter) leave();
      if (exitAt) {
        var progress = (clock - exitAt) / BOOT.drain;
        if (progress >= 1 || !view) return finish();
        drain(progress);
      } else if (clock < BOOT.title) {
        paintBoot();
      } else {
        rainDue -= step;
        if (view && rainDue <= 0) {
          rain();
          rainDue = 33;
        }
        paintTitle();
      }
      frame = requestAnimationFrame(tick);
    }

    setup();
    paintBoot();
    ["click", "wheel", "touchmove"].forEach(function (type) {
      window.addEventListener(type, leave, { passive: true });
    });
    window.addEventListener("keydown", onKey);
    window.addEventListener("resize", setup);
    frame = requestAnimationFrame(tick);
  }

  function reboot() {
    window.scrollTo({ top: 0, behavior: "instant" });
    // Wait for the current click to finish, otherwise it would skip the boot screen.
    setTimeout(playIntro, 0);
  }

  if (root.classList.contains("intro-on")) {
    playIntro();
  } else if (!reduced.matches && photo) {
    if (photo.complete) decodePhoto();
    else photo.addEventListener("load", decodePhoto, { once: true });
  }

  $$("[data-intro-replay]").forEach(function (button) {
    button.addEventListener("click", reboot);
  });

  var frameEl = document.querySelector("[data-portrait-frame]");
  if (frameEl) {
    frameEl.addEventListener("pointerenter", function () {
      if (!reduced.matches) decodePhoto();
    });
  }

  /* ---------- Hero rain, brighter around the pointer ---------- */

  function heroRain(canvas) {
    var view = null;
    var drops = [];
    var timer = 0;
    var seen = false;
    var width = 0;
    var pointer = null;

    function step() {
      var ctx = view.ctx;
      ctx.globalCompositeOperation = "destination-out";
      ctx.fillStyle = "rgba(0, 0, 0, 0.07)";
      ctx.fillRect(0, 0, view.width, view.height);
      ctx.globalCompositeOperation = "source-over";
      ctx.fillStyle = view.color;
      drops.forEach(function (drop, i) {
        drop.row += drop.speed;
        if (drop.row >= 0) ctx.fillText(pick(GLYPHS), (i + 0.5) * view.cell, Math.floor(drop.row) * view.cell);
        if (drop.row * view.cell > view.height) drop.row = -Math.random() * 30;
      });
      if (pointer) {
        for (var k = 0; k < 9; k += 1) {
          var x = pointer.x + (Math.random() - 0.5) * 190;
          var y = pointer.y + (Math.random() - 0.5) * 190;
          x = (Math.floor(x / view.cell) + 0.5) * view.cell;
          y = Math.floor(y / view.cell) * view.cell;
          ctx.clearRect(x - view.cell / 2, y, view.cell, view.cell);
          ctx.fillText(pick(GLYPHS), x, y);
        }
      }
    }

    function reset() {
      view = prepare(canvas, 22);
      if (!view) return;
      view.color = getComputedStyle(canvas).color;
      drops = newDrops(view, 40);
      for (var i = 0; i < 70; i += 1) step();
    }

    function sync() {
      var run = view && seen && !document.hidden && !reduced.matches;
      if (run && !timer) timer = setInterval(step, 80);
      if (!run && timer) {
        clearInterval(timer);
        timer = 0;
      }
    }

    new ResizeObserver(function () {
      if (canvas.clientWidth === width) return;
      width = canvas.clientWidth;
      reset();
      sync();
    }).observe(canvas);
    new IntersectionObserver(function (entries) {
      seen = entries[entries.length - 1].isIntersecting;
      sync();
    }).observe(canvas);
    canvas.parentElement.addEventListener("pointermove", function (event) {
      var box = canvas.getBoundingClientRect();
      pointer = { x: event.clientX - box.left, y: event.clientY - box.top };
    });
    canvas.parentElement.addEventListener("pointerleave", function () { pointer = null; });
    document.addEventListener("visibilitychange", sync);
    reduced.addEventListener("change", sync);
    window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", reset);
    var meta = document.querySelector('meta[name="color-scheme"]');
    if (meta) new MutationObserver(reset).observe(meta, { attributes: true });
  }

  $$("[data-hero-rain]").forEach(heroRain);

  /* ---------- Terminal ---------- */

  function terminal(form) {
    var input = form.querySelector("input");
    var log = document.querySelector("[data-term-log]");
    var commands = $$("[data-term-commands] [data-cmd]");
    var chips = document.querySelector(".term-chips");
    var quiz = document.querySelector("[data-quiz]");
    var past = [];
    var cursor = 0;
    var round = null; // { index, right } while the quiz is running

    function print(text, className) {
      var line = document.createElement("p");
      if (className) line.className = className;
      line.textContent = text;
      log.append(line);
      log.scrollTop = log.scrollHeight;
    }

    function chip(label) {
      var button = document.createElement("button");
      button.type = "button";
      button.setAttribute("data-term-run", label);
      button.textContent = label;
      return button;
    }

    function ask() {
      var question = quiz.children[round.index];
      print(round.index + 1 + "/" + quiz.children.length + " " + question.textContent);
      var options = question.getAttribute("data-options").split(" ");
      chips.replaceChildren.apply(chips, options.concat(quiz.getAttribute("data-quit")).map(chip));
    }

    function label(text) {
      input.placeholder = text;
      input.setAttribute("aria-label", text);
    }

    function startQuiz() {
      round = { index: 0, right: 0, chips: Array.from(chips.children), prompt: input.placeholder };
      label(quiz.getAttribute("data-prompt"));
      ask();
    }

    function endQuiz(text) {
      print(text);
      chips.replaceChildren.apply(chips, round.chips);
      label(round.prompt);
      round = null;
    }

    function answer(text) {
      var question = quiz.children[round.index];
      if (text.toLowerCase() === quiz.getAttribute("data-quit")) {
        endQuiz(quiz.getAttribute("data-stopped"));
        return;
      }
      if (question.getAttribute("data-options").split(" ").indexOf(text) === -1) {
        print(quiz.getAttribute("data-retry"));
        return;
      }
      var right = text === question.getAttribute("data-answer");
      if (right) round.right += 1;
      print(quiz.getAttribute(right ? "data-right" : "data-wrong") + " " + question.getAttribute("data-why"), right ? "" : "term-miss");
      round.index += 1;
      if (round.index < quiz.children.length) {
        ask();
      } else {
        endQuiz(quiz.getAttribute("data-end").replace("{n}", round.right).replace("{total}", quiz.children.length));
      }
    }

    function run(raw) {
      var text = raw.trim();
      if (!text) return;
      if (round) {
        print("$ " + text, "term-echo");
        answer(text);
        return;
      }
      past.push(text);
      cursor = past.length;
      print("$ " + text, "term-echo");
      var word = text.toLowerCase().split(/\s+/)[0];
      var match = commands.find(function (el) {
        return el.getAttribute("data-cmd").split(" ").indexOf(word) !== -1;
      });
      if (!match) {
        print(form.getAttribute("data-unknown").replace("{cmd}", word));
        return;
      }
      if (match.textContent) print(match.textContent);
      var action = match.getAttribute("data-do");
      if (action === "clear") log.textContent = "";
      if (action === "reboot") setTimeout(reboot, 350);
      if (action === "play") document.dispatchEvent(new CustomEvent("snake:open"));
      if (action === "quiz") startQuiz();
      if (action === "theme") document.querySelector("[data-theme-toggle]").click();
      if (action && action.charAt(0) === "#") {
        setTimeout(function () { document.querySelector(action).scrollIntoView(); }, 450);
      }
    }

    form.addEventListener("submit", function (event) {
      event.preventDefault();
      run(input.value);
      input.value = "";
    });
    input.addEventListener("keydown", function (event) {
      if (event.key !== "ArrowUp" && event.key !== "ArrowDown") return;
      event.preventDefault();
      cursor = Math.max(0, Math.min(past.length, cursor + (event.key === "ArrowUp" ? -1 : 1)));
      input.value = past[cursor] || "";
    });
    chips.addEventListener("click", function (event) {
      var button = event.target.closest("[data-term-run]");
      if (!button) return;
      run(button.getAttribute("data-term-run"));
      // The quiz swaps the chips, so keep keyboard users on the row they were using.
      if (!button.isConnected) chips.querySelector("button").focus({ preventScroll: true });
    });
  }

  $$("[data-term-form]").forEach(terminal);

  /* ---------- Scroll reveals, counters, click pixels ---------- */

  if (reduced.matches) return;

  function countUp(el) {
    var target = Number(el.textContent);
    var tick = 0;
    var timer = setInterval(function () {
      tick += 1;
      el.textContent = String(Math.round((target * tick) / 22));
      if (tick >= 22) clearInterval(timer);
    }, 45);
  }

  // Only elements still below the fold are held back, so nothing visible ever disappears.
  var watcher = new IntersectionObserver(function (entries) {
    entries.forEach(function (entry) {
      if (!entry.isIntersecting) return;
      watcher.unobserve(entry.target);
      if (entry.target.hasAttribute("data-count")) countUp(entry.target);
      else entry.target.classList.replace("fx-wait", "fx-in");
    });
  }, { rootMargin: "0px 0px -6% 0px" });

  $$("[data-fx], .section-head h2").forEach(function (el) {
    if (el.getBoundingClientRect().top < window.innerHeight) return;
    el.classList.add("fx-wait");
    watcher.observe(el);
  });
  $$("[data-count]").forEach(function (el) { watcher.observe(el); });

  document.addEventListener("click", function (event) {
    if (playing || !event.detail) return;
    for (var i = 0; i < 10; i += 1) {
      var pixel = document.createElement("i");
      pixel.className = "click-pixel px-" + (i % 3);
      pixel.style.left = event.clientX + "px";
      pixel.style.top = event.clientY + "px";
      document.body.append(pixel);
      var angle = (i / 10) * Math.PI * 2;
      var reach = 26 + Math.random() * 34;
      pixel.animate(
        [
          { transform: "translate(-50%, -50%)" },
          { transform: "translate(" + Math.cos(angle) * reach + "px," + Math.sin(angle) * reach + "px) scale(0)" }
        ],
        { duration: 420, easing: "steps(7)" }
      ).onfinish = function () { this.effect.target.remove(); };
    }
  });
})();
