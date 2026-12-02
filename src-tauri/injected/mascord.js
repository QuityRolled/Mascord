// Mascord bootstrap
// Discord sayfasina, sayfanin kendi script'lerinden ONCE enjekte edilir
// (Tauri `initialization_script`). Her top-level navigasyonda yeniden calisir.
(function () {
  "use strict";

  var ORIGIN_PATTERN = /^https:\/\/([a-z0-9-]+\.)*discord\.com$/i;
  if (!ORIGIN_PATTERN.test(location.origin)) return;

  function invoke(cmd, args) {
    var global = window.__TAURI__;
    if (global && global.core && typeof global.core.invoke === "function") {
      return global.core.invoke(cmd, args);
    }
    var internals = window.__TAURI_INTERNALS__;
    if (internals && typeof internals.invoke === "function") {
      return internals.invoke(cmd, args);
    }
    return Promise.reject(new Error("Mascord: Tauri IPC bulunamadi"));
  }

  function markDocument() {
    var root = document.documentElement;
    if (!root || root.classList.contains("mascord")) return;
    root.classList.add("mascord");
    root.setAttribute("data-mascord-version", String(api.version));

    var style = document.createElement("style");
    style.id = "mascord-base";
    style.textContent =
      ":root.mascord{--mascord-accent:#7c5cff}" +
      ".mascord ::-webkit-scrollbar{width:10px}" +
      ".mascord ::-webkit-scrollbar-thumb{background:rgba(124,92,255,.45);border-radius:8px}";
    document.head && document.head.appendChild(style);
  }

  var api = {
    name: "Mascord",
    version: "0.0.0-dev",
    platform: "unknown",
    invoke: invoke,
    getSettings: function () {
      return invoke("mascord_get_settings");
    },
    setSettings: function (settings) {
      return invoke("mascord_set_settings", { settings: settings });
    },
    showWindow: function () {
      return invoke("mascord_show_window");
    },
    quit: function () {
      return invoke("mascord_quit");
    }
  };

  Object.defineProperty(window, "Mascord", {
    value: api,
    writable: false,
    configurable: true,
    enumerable: true
  });

  invoke("mascord_app_info")
    .then(function (info) {
      api.version = info.version;
      api.platform = info.platform;
      console.info("[Mascord] " + info.name + " " + info.version + " / Tauri " + info.tauri_version);
    })
    .catch(function (error) {
      console.warn("[Mascord] surum bilgisi alinamadi:", error);
    });

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", markDocument, { once: true });
  } else {
    markDocument();
  }
})();
