// Snake inside the home-page terminal, opened by the "jogar"/"play" command (retro.js fires
// the "snake:open" event). The snake eats letters in order to spell words; edges wrap around,
// so only biting its own body ends a round.
(function () {
  "use strict";

  var game = document.querySelector("[data-game]");
  if (!game) return;

  var COLS = 20;
  var ROWS = 15;
  var CELL = 24;
  var STORAGE_KEY = "venelouis-snake";
  var KEYS = {
    ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right",
    w: "up", s: "down", a: "left", d: "right"
  };
  var MOVES = { up: [0, -1], down: [0, 1], left: [-1, 0], right: [1, 0] };
  var COLORS = ["#b0f588", "#ffad72", "#80baff"];

  var body = game.parentElement;
  var board = game.querySelector("[data-game-board]");
  var canvas = game.querySelector("canvas");
  var ctx = canvas.getContext("2d");
  var wordEl = game.querySelector("[data-game-word]");
  var scoreEl = game.querySelector("[data-game-score]");
  var bestEl = game.querySelector("[data-game-best]");
  var message = game.querySelector("[data-game-message]");
  var words = game.getAttribute("data-words").split(" ");
  var text = game.dataset;

  var state = "closed"; // closed, ready, playing, paused, over
  var snake, heading, turns, food, score, wordIndex, letters, speed, grow, party;
  var timer = 0;
  var opener = null;
  var best = 0;
  try {
    best = Number(localStorage.getItem(STORAGE_KEY)) || 0;
  } catch (e) {}

  function say(value) {
    message.textContent = value;
    message.hidden = !value;
  }

  function word() {
    return words[wordIndex % words.length];
  }

  function hits(x, y, from) {
    return snake.some(function (part, i) { return i >= from && part[0] === x && part[1] === y; });
  }

  function placeFood() {
    var free = [];
    for (var y = 0; y < ROWS; y += 1) {
      for (var x = 0; x < COLS; x += 1) if (!hits(x, y, 0)) free.push([x, y]);
    }
    food = free[Math.floor(Math.random() * free.length)];
  }

  function paintStatus() {
    wordEl.replaceChildren();
    Array.from(word()).forEach(function (letter, i) {
      var cell = document.createElement("span");
      cell.textContent = letter;
      if (i < letters) cell.className = "is-eaten";
      if (i === letters) cell.className = "is-next";
      wordEl.append(cell);
    });
    scoreEl.textContent = String(score);
    bestEl.textContent = String(best);
  }

  function draw() {
    ctx.fillStyle = "#0c1424";
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.fillStyle = "#1c2940";
    for (var y = 0; y < ROWS; y += 1) {
      for (var x = 0; x < COLS; x += 1) ctx.fillRect(x * CELL + 11, y * CELL + 11, 2, 2);
    }

    ctx.fillStyle = "#ffad72";
    ctx.fillRect(food[0] * CELL, food[1] * CELL, CELL, CELL);
    ctx.fillStyle = "#07120a";
    ctx.font = "26px VT323, ui-monospace, monospace";
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.fillText(word()[letters], food[0] * CELL + CELL / 2, food[1] * CELL + CELL / 2 + 1);

    snake.forEach(function (part, i) {
      ctx.fillStyle = state === "over" ? "#7f91ad" : COLORS[party ? (i + party) % 3 : 0];
      if (i === 0 && state !== "over") ctx.fillStyle = "#f1f5fb";
      ctx.fillRect(part[0] * CELL + 1, part[1] * CELL + 1, CELL - 2, CELL - 2);
    });

    // Eyes look where the snake is going
    var move = MOVES[heading];
    var cx = snake[0][0] * CELL + CELL / 2 + move[0] * 5;
    var cy = snake[0][1] * CELL + CELL / 2 + move[1] * 5;
    ctx.fillStyle = "#07120a";
    [-5, 5].forEach(function (side) {
      ctx.fillRect(cx - 2 + (move[1] ? side : 0), cy - 2 + (move[0] ? side : 0), 4, 4);
    });
  }

  function reset() {
    snake = [[7, 7], [6, 7], [5, 7], [4, 7]];
    heading = "right";
    turns = [];
    score = 0;
    wordIndex = 0;
    letters = 0;
    speed = 165;
    grow = 0;
    party = 0;
    placeFood();
    state = "ready";
    say(text.ready);
    paintStatus();
    draw();
  }

  function stop() {
    clearTimeout(timer);
    timer = 0;
  }

  function play() {
    stop();
    state = "playing";
    say("");
    timer = setTimeout(step, speed);
  }

  function pause() {
    if (state !== "playing") return;
    stop();
    state = "paused";
    say(text.paused);
  }

  function gameOver() {
    stop();
    state = "over";
    var record = score > best;
    if (record) {
      best = score;
      try {
        localStorage.setItem(STORAGE_KEY, String(best));
      } catch (e) {}
    }
    say((record ? text.record : text.over).replace("{n}", score));
    paintStatus();
    draw();
  }

  function eat() {
    grow += 1;
    score += 10;
    letters += 1;
    if (letters === word().length) {
      score += 50;
      wordIndex += 1;
      letters = 0;
      speed = Math.max(85, speed - 9);
      party = 9;
    }
    placeFood();
    paintStatus();
  }

  function step() {
    if (turns.length) heading = turns.shift();
    var move = MOVES[heading];
    var x = (snake[0][0] + move[0] + COLS) % COLS;
    var y = (snake[0][1] + move[1] + ROWS) % ROWS;
    if (grow) grow -= 1;
    else snake.pop();
    if (hits(x, y, 0)) return gameOver();
    snake.unshift([x, y]);
    if (party) party -= 1;
    if (x === food[0] && y === food[1]) eat();
    draw();
    timer = setTimeout(step, speed);
  }

  function steer(direction) {
    if (state === "over") return;
    var current = turns.length ? turns[turns.length - 1] : heading;
    var a = MOVES[current];
    var b = MOVES[direction];
    var reverse = a[0] + b[0] === 0 && a[1] + b[1] === 0;
    if (!reverse && direction !== current && turns.length < 2) turns.push(direction);
    if (state !== "playing") play();
  }

  function confirm() {
    if (state === "over") reset();
    if (state === "playing") pause();
    else play();
  }

  function open() {
    if (state !== "closed") return;
    opener = document.activeElement;
    // Keep the window the same size so the page does not jump.
    body.style.minHeight = body.offsetHeight + "px";
    body.classList.add("is-gaming");
    game.hidden = false;
    reset();
    board.focus({ preventScroll: true });
    game.scrollIntoView({ block: "nearest" });
  }

  function close() {
    stop();
    state = "closed";
    game.hidden = true;
    body.classList.remove("is-gaming");
    body.style.minHeight = "";
    if (opener && opener.focus) opener.focus({ preventScroll: true });
  }

  document.addEventListener("snake:open", open);
  game.querySelector("[data-game-close]").addEventListener("click", close);

  game.addEventListener("keydown", function (event) {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.key === "Escape") {
      event.preventDefault();
      close();
      return;
    }
    var direction = KEYS[event.key] || KEYS[event.key.toLowerCase()];
    if (direction) {
      event.preventDefault();
      steer(direction);
    } else if (event.target === board && (event.key === "Enter" || event.key === " ")) {
      event.preventDefault();
      if (!event.repeat) confirm();
    }
  });

  // Touch: swipe on the board (turns mid-gesture), tap to start, pause or play again.
  var start = null;
  board.addEventListener("pointerdown", function (event) {
    start = { x: event.clientX, y: event.clientY, moved: false };
  });
  board.addEventListener("pointermove", function (event) {
    if (!start) return;
    var dx = event.clientX - start.x;
    var dy = event.clientY - start.y;
    if (Math.max(Math.abs(dx), Math.abs(dy)) < 22) return;
    steer(Math.abs(dx) > Math.abs(dy) ? (dx > 0 ? "right" : "left") : dy > 0 ? "down" : "up");
    start = { x: event.clientX, y: event.clientY, moved: true };
  });
  board.addEventListener("pointerup", function () {
    if (start && !start.moved) confirm();
    start = null;
  });
  board.addEventListener("pointercancel", function () { start = null; });

  game.querySelectorAll("[data-game-turn]").forEach(function (button) {
    button.addEventListener("pointerdown", function (event) {
      event.preventDefault();
      steer(button.getAttribute("data-game-turn"));
    });
    // Keyboard and assistive tech activate buttons through click without a pointer.
    button.addEventListener("click", function (event) {
      if (!event.detail) steer(button.getAttribute("data-game-turn"));
    });
  });

  // Safari does not focus tapped buttons, so losing focus to nothing must not pause the game.
  game.addEventListener("focusout", function (event) {
    if (event.relatedTarget && !game.contains(event.relatedTarget)) pause();
  });
  document.addEventListener("pointerdown", function (event) {
    if (!game.contains(event.target)) pause();
  });
  document.addEventListener("visibilitychange", function () {
    if (document.hidden) pause();
  });
  new IntersectionObserver(function (entries) {
    if (!entries[entries.length - 1].isIntersecting) pause();
  }).observe(board);
})();
