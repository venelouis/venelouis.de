(function () {
  "use strict";

  var STORAGE_KEY = "venelouis-color-scheme";
  var colorMeta = document.querySelector('meta[name="color-scheme"]');
  var themeToggle = document.querySelector("[data-theme-toggle]");
  var darkQuery = window.matchMedia("(prefers-color-scheme: dark)");

  function getSystemScheme() {
    return darkQuery.matches ? "dark" : "light";
  }

  function getStoredScheme() {
    try {
      var val = localStorage.getItem(STORAGE_KEY);
      return val === "light" || val === "dark" ? val : null;
    } catch (e) {
      return null;
    }
  }

  function applySchemeValue(stored) {
    if (!colorMeta) return;
    colorMeta.content = stored === "light" || stored === "dark" ? stored : "light dark";
  }

  function syncThemeButtonState() {
    if (!themeToggle) return;
    var rendered = getStoredScheme() || getSystemScheme();
    themeToggle.setAttribute("aria-pressed", rendered === "dark" ? "true" : "false");
  }

  if (themeToggle) {
    syncThemeButtonState();
    themeToggle.addEventListener("click", function () {
      var rendered = getStoredScheme() || getSystemScheme();
      var target = rendered === "dark" ? "light" : "dark";
      var system = getSystemScheme();

      if (target === system) {
        try {
          localStorage.removeItem(STORAGE_KEY);
        } catch (e) {}
        applySchemeValue(null);
      } else {
        try {
          localStorage.setItem(STORAGE_KEY, target);
        } catch (e) {}
        applySchemeValue(target);
      }
      syncThemeButtonState();
    });
  }

  window.addEventListener("storage", function (event) {
    if (event.key === STORAGE_KEY) {
      applySchemeValue(getStoredScheme());
      syncThemeButtonState();
    }
  });

  if (typeof darkQuery.addEventListener === "function") {
    darkQuery.addEventListener("change", syncThemeButtonState);
  }

  // Responsive site navigation (native Popover with fallback for older browsers)
  var header = document.querySelector("[data-site-header]");
  var navInner = document.querySelector("[data-nav-inner]");
  var menuButton = document.querySelector("[data-menu-button]");
  var siteMenu = document.getElementById("site-menu");

  if (header && navInner && menuButton && siteMenu) {
    var supportsPopover = Object.hasOwn(HTMLElement.prototype, "popover");
    var lastMeasuredWidth = 0;

    function updateNavLayout() {
      var headerWidth = header.clientWidth;
      var wasWide = header.classList.contains("is-wide");
      if (!wasWide && lastMeasuredWidth > 0 && headerWidth <= lastMeasuredWidth) {
        return;
      }

      var wasOpen = supportsPopover
        ? siteMenu.matches(":popover-open")
        : siteMenu.classList.contains("is-open-fallback");

      header.classList.add("is-measuring");
      header.classList.add("is-wide");
      siteMenu.removeAttribute("popover");
      var fitsInline = navInner.scrollWidth <= navInner.clientWidth + 1;
      lastMeasuredWidth = headerWidth;

      if (fitsInline) {
        siteMenu.classList.remove("is-open-fallback");
        menuButton.setAttribute("aria-expanded", "false");
      } else {
        header.classList.remove("is-wide");
        if (supportsPopover) {
          siteMenu.setAttribute("popover", "auto");
          if (wasOpen && typeof siteMenu.showPopover === "function") {
            try {
              siteMenu.showPopover();
            } catch (e) {}
          }
        }
      }

      requestAnimationFrame(function () {
        header.classList.remove("is-measuring");
      });
    }

    if (!supportsPopover) {
      menuButton.addEventListener("click", function () {
        var open = siteMenu.classList.toggle("is-open-fallback");
        menuButton.setAttribute("aria-expanded", open ? "true" : "false");
      });
      document.addEventListener("keydown", function (event) {
        if (event.key === "Escape" && siteMenu.classList.contains("is-open-fallback")) {
          siteMenu.classList.remove("is-open-fallback");
          menuButton.setAttribute("aria-expanded", "false");
        }
      });
    }

    siteMenu.querySelectorAll("a").forEach(function (link) {
      link.addEventListener("click", function () {
        if (supportsPopover && siteMenu.matches(":popover-open")) {
          try {
            siteMenu.hidePopover();
          } catch (e) {}
        }
        siteMenu.classList.remove("is-open-fallback");
      });
    });

    if (typeof ResizeObserver === "function") {
      var ro = new ResizeObserver(updateNavLayout);
      ro.observe(header);
      ro.observe(siteMenu);
    } else {
      window.addEventListener("resize", updateNavLayout);
    }
    updateNavLayout();
    // The web fonts change how wide the menu is, so measure again once they are in.
    if (document.fonts && document.fonts.ready) {
      document.fonts.ready.then(function () {
        lastMeasuredWidth = 0;
        updateNavLayout();
      });
    }
  }

  // Progressive enhancement for /credenciais/ & /en/credentials/ (Credly + LinkedIn filters)
  document.querySelectorAll("[data-badge-browser]").forEach(function (filterRoot) {
    var filterButtons = filterRoot.querySelectorAll("[data-issuer-filter]");
    var searchInput = filterRoot.querySelector("[data-badge-search]");
    var badgeCards = filterRoot.querySelectorAll("[data-badge-card]");
    var countEl = filterRoot.querySelector("[data-badge-count]");
    var activeIssuer = "all";

    function applyBadgeFilters() {
      var query = searchInput ? searchInput.value.trim().toLowerCase() : "";
      var visible = 0;

      badgeCards.forEach(function (card) {
        var issuer = card.getAttribute("data-issuer") || "";
        var haystack = card.getAttribute("data-search") || "";
        var matchesIssuer = activeIssuer === "all" || issuer === activeIssuer;
        var matchesQuery = !query || haystack.indexOf(query) !== -1;
        var show = matchesIssuer && matchesQuery;
        card.hidden = !show;
        if (show) visible += 1;
      });

      if (countEl) {
        var template = countEl.getAttribute("data-count-template") || "{n}";
        countEl.textContent = template.replace("{n}", String(visible));
      }
    }

    filterButtons.forEach(function (btn) {
      btn.addEventListener("click", function () {
        activeIssuer = btn.getAttribute("data-issuer-filter") || "all";
        filterButtons.forEach(function (b) {
          b.setAttribute("aria-pressed", b === btn ? "true" : "false");
        });
        applyBadgeFilters();
      });
    });

    if (searchInput) {
      searchInput.addEventListener("input", applyBadgeFilters);
    }
  });
})();
