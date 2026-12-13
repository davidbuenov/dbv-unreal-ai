// =============================================================================
// dbv-tauri-starter — Menú «Temas y colores»: catálogo y aplicación de temas
// Copyright (c) 2026 David Bueno Vallejo
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// CANÓNICO: es el mismo fichero en todas las apps DBV. Se cambia en dbv-tauri-starter y se lleva a cada app
// con `scripts/sync-ai.mjs`. Lo propio de cada app va en `themeConfig.js`, que se carga antes.
//
// Se carga en el <head>, sin `defer`, para aplicar el tema ANTES de pintar: escribe una hoja
// `<style id="theme-tokens">` con una regla `:root[data-theme="<id>"]` por tema y fija `data-theme`. No pone
// estilos en línea en <html>, que ganarían a una hoja de impresión.
//
// El Personalizado sale de `localStorage`, que se puede manipular: solo se aceptan colores `#rrggbb` de una lista
// cerrada de nombres, así que un valor guardado no puede colar `url(`, `;}` ni `@import`.
//
// Script clásico (IIFE) que deja su API en `globalThis.DBVThemes`; con un empaquetador basta con importarlo.
(function (root) {
  'use strict';

  var config = root.DBV_THEME_CONFIG || {};
  var STORAGE_KEY = config.storageKey || 'dbv-theme';
  var SLOTS_KEY = config.slotsKey || STORAGE_KEY + '-slots';
  var CUSTOM_KEY = config.customKey || STORAGE_KEY + '-custom';
  /** Tema del que parte el Personalizado y al que se cae si algo falla. */
  var BASE_THEME = 'dark';

  /** Los 18 colores editables del Personalizado (lista cerrada de nombres). */
  var CUSTOM_THEME_KEYS = [
    '--bg-primary', '--bg-secondary', '--bg-tertiary',
    '--text-primary', '--text-secondary', '--text-muted',
    '--accent', '--accent-hover', '--border', '--code-bg',
    '--code-keyword', '--code-string', '--code-comment', '--code-function',
    '--code-number', '--code-tag', '--code-class', '--code-operator'
  ];

  /** Avisos, en el orden de las listas de abajo. Los `--status-*` que usa la IA salen de aquí. */
  var ALERT_KEYS = ['--alert-note', '--alert-tip', '--alert-important', '--alert-warning', '--alert-caution'];
  var GITHUB_DARK_ALERTS = ['#58a6ff', '#3fb950', '#a371f7', '#d29922', '#f85149'];
  var GITHUB_LIGHT_ALERTS = ['#0969da', '#1a7f37', '#8250df', '#9a6700', '#cf222e'];

  var ON_ACCENT_LIGHT = '#ffffff';
  var ON_ACCENT_DARK = '#0b0c0d';
  var HEX_RE = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i;

  /** `#rgb` o `#rrggbb` → `#rrggbb` en minúsculas; cualquier otra cosa → null. */
  function normalizeHex(value) {
    var match = typeof value === 'string' ? HEX_RE.exec(value.trim()) : null;
    var body = match ? match[1].toLowerCase() : null;
    if (body && body.length === 3) body = body.replace(/./g, '$&$&');
    return body ? '#' + body : null;
  }

  function channels(hex) {
    return [1, 3, 5].map(function (i) { return parseInt(hex.slice(i, i + 2), 16); });
  }

  /** Luminancia relativa WCAG, o null si no es un color. */
  function relativeLuminance(hex) {
    var full = normalizeHex(hex);
    var result = null;
    if (full) {
      var c = channels(full).map(function (value) {
        var v = value / 255;
        return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
      });
      result = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    }
    return result;
  }

  /** Contraste WCAG entre dos colores (1 a 21); 1 si alguno no es un color. */
  function contrastRatio(fg, bg) {
    var l1 = relativeLuminance(fg);
    var l2 = relativeLuminance(bg);
    return l1 === null || l2 === null ? 1 : (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
  }

  /** Contraste mínimo de un texto y de lo que delimita un control (WCAG 2.2 AA, 1.4.3 y 1.4.11). */
  var MIN_TEXT = 4.5;
  var MIN_CONTROL = 3;
  /** Cuánto se rebaja un color para hacer el fondo de su propio distintivo o aviso (lo más que usan las hojas de estilo). */
  var TINT = 0.15;

  /** `color` rebajado sobre `ground`: el fondo de un distintivo. */
  function tinted(color, ground) {
    return ground.map(function (v, i) { return Math.round(v + (color[i] - v) * TINT); });
  }

  function toHex(rgb) {
    return '#' + rgb.map(function (v) { return ('0' + v.toString(16)).slice(-2); }).join('');
  }

  /**
   * `hex` aclarado (tema oscuro) u oscurecido (tema claro) lo justo para distinguirse de todos los `grounds` y, si se
   * pasan `badgeGrounds`, también de sí mismo rebajado sobre ellos. Si ya cumple, no cambia.
   */
  function legible(hex, grounds, isDark, badgeGrounds, min) {
    var start = channels(hex);
    var target = isDark ? 255 : 0;
    var current = hex;
    function unreadable() {
      var own = (badgeGrounds || []).map(function (bg) { return toHex(tinted(channels(current), channels(bg))); });
      return grounds.concat(own).some(function (bg) { return contrastRatio(current, bg) < (min || MIN_TEXT); });
    }
    for (var step = 1; step <= 20 && unreadable(); step += 1) {
      current = toHex(start.map(function (v) { return Math.round(v + ((target - v) * step) / 20); }));
    }
    return current;
  }

  function isDarkHex(hex) {
    var lum = relativeLuminance(hex);
    return lum === null ? true : lum <= 0.18;
  }

  /** Todos los colores de un tema: los 18 de la paleta, los avisos y los que se deducen de ellos. */
  function buildTokens(base, isDark, alerts) {
    var tokens = {};
    var pages = [base['--bg-primary'], base['--bg-secondary']];
    var grounds = pages.concat(base['--bg-tertiary']);
    CUSTOM_THEME_KEYS.forEach(function (k) { tokens[k] = base[k]; });
    // Los avisos y los enlaces son texto, y los avisos van además sobre su propio color rebajado.
    ALERT_KEYS.forEach(function (k, i) { tokens[k] = legible(alerts[i], grounds, isDark, pages); });
    tokens['--accent-text'] = legible(base['--accent'], grounds, isDark, pages);
    tokens['--control-border'] = legible(base['--border'], grounds, isDark, null, MIN_CONTROL);
    tokens['--status-ok'] = tokens['--alert-tip'];
    tokens['--status-warn'] = tokens['--alert-warning'];
    tokens['--status-warning'] = tokens['--alert-warning'];
    tokens['--status-error'] = tokens['--alert-caution'];
    var accent = base['--accent'];
    tokens['--on-accent'] = contrastRatio(ON_ACCENT_LIGHT, accent) >= contrastRatio(ON_ACCENT_DARK, accent) ? ON_ACCENT_LIGHT : ON_ACCENT_DARK;
    tokens['--quote-bg'] = 'rgba(' + channels(accent).join(', ') + ', ' + (isDark ? 0.08 : 0.05) + ')';
    tokens['--shadow'] = isDark ? 'rgba(0, 0, 0, 0.4)' : 'rgba(0, 0, 0, 0.12)';
    var extra = typeof config.extraTokens === 'function' ? config.extraTokens(Object.assign({}, tokens), isDark) : null;
    return Object.assign(tokens, extra || {});
  }

  function curated(id, icon, nameKey, isDark, values, alerts) {
    var base = {};
    CUSTOM_THEME_KEYS.forEach(function (k, i) { base[k] = values[i]; });
    // Solo en los curados: los 18 del Personalizado los elige quien lo usa, y el editor ya avisa si se leen mal.
    var grounds = [base['--bg-primary'], base['--bg-secondary'], base['--bg-tertiary']];
    ['--text-secondary', '--text-muted'].forEach(function (k) { base[k] = legible(base[k], grounds, isDark); });
    CUSTOM_THEME_KEYS.forEach(function (k) { if (/^--code-(?!bg)/.test(k)) base[k] = legible(base[k], [base['--code-bg']], isDark); });
    return { id: id, icon: icon, nameKey: nameKey, isDark: isDark, tokens: buildTokens(base, isDark, alerts) };
  }

  //                                    bg-1       bg-2       bg-3       text-1     text-2     muted      accent     accent-h   border     code-bg    keyword    string     comment    function   number     tag        class      operator
  var CURATED_THEMES = [
    curated('dark', '🌙', 'dark', true,
      ['#0d1117', '#161b22', '#21262d', '#f0f6fc', '#9da7b3', '#848d97', '#58a6ff', '#79c0ff', '#30363d', '#161b22', '#e2a8ff', '#85e89d', '#9ca3af', '#ffa657', '#79c0ff', '#ff7b72', '#ffd580', '#7ee7d8'],
      GITHUB_DARK_ALERTS),
    curated('light', '☀️', 'light', false,
      ['#ffffff', '#f6f8fa', '#eaeef2', '#1f2328', '#57606a', '#636c76', '#0969da', '#0550ae', '#d0d7de', '#f6f8fa', '#cf222e', '#0a3069', '#6e7781', '#8250df', '#0550ae', '#116329', '#953800', '#24292f'],
      GITHUB_LIGHT_ALERTS),
    curated('sepia', '📜', 'sepia', false,
      ['#faf3e0', '#f2e8cc', '#e8d9b5', '#3b2c1a', '#6b5240', '#765c47', '#8b4513', '#6b340f', '#d4bc8a', '#f2e8cc', '#9a3324', '#46613e', '#765c47', '#8b4513', '#6b4f8f', '#7a4419', '#8d5510', '#5a4332'],
      GITHUB_LIGHT_ALERTS),
    curated('high-contrast', '◐', 'highContrast', true,
      ['#000000', '#0c0c0c', '#1c1c1c', '#ffffff', '#e2e8f0', '#b8c2cc', '#4dabff', '#82c8ff', '#6b7280', '#0c0c0c', '#ff7edb', '#72f1b8', '#cbd5e1', '#ffd166', '#7cc4ff', '#ff6b6b', '#fde047', '#67e8f9'],
      ['#4dabff', '#72f1b8', '#ff7edb', '#ffd166', '#ff6b6b']),
    curated('nord', '❄', 'nord', true,
      ['#2e3440', '#3b4252', '#434c5e', '#eceff4', '#d8dee9', '#aeb9cc', '#88c0d0', '#8fbcbb', '#4c566a', '#3b4252', '#9ec0e6', '#a3be8c', '#aeb9cc', '#88c0d0', '#d4a6cb', '#eb8b93', '#ebcb8b', '#8fbcbb'],
      ['#88c0d0', '#a3be8c', '#d4a6cb', '#ebcb8b', '#eb8b93']),
    curated('dracula', '🦇', 'dracula', true,
      ['#282a36', '#21222c', '#343746', '#f8f8f2', '#cbd2e6', '#98a2c7', '#bd93f9', '#d1b3ff', '#44475a', '#21222c', '#ff79c6', '#f1fa8c', '#9ca7cc', '#50fa7b', '#bd93f9', '#ff6e6e', '#ffb86c', '#8be9fd'],
      ['#8be9fd', '#50fa7b', '#bd93f9', '#ffb86c', '#ff6e6e']),
    curated('catppuccin-mocha', '☕', 'catppuccinMocha', true,
      ['#1e1e2e', '#181825', '#313244', '#cdd6f4', '#bac2de', '#9399b2', '#89b4fa', '#b4befe', '#45475a', '#181825', '#cba6f7', '#a6e3a1', '#9399b2', '#89b4fa', '#fab387', '#f38ba8', '#f9e2af', '#94e2d5'],
      ['#89b4fa', '#a6e3a1', '#cba6f7', '#f9e2af', '#f38ba8']),
    curated('catppuccin-latte', '🥛', 'catppuccinLatte', false,
      ['#eff1f5', '#e6e9ef', '#dce0e8', '#2e3248', '#4c4f69', '#6c6f85', '#1e66f5', '#1750c4', '#bcc0cc', '#e6e9ef', '#7830c9', '#2c6d24', '#5c5f77', '#1754cc', '#9c4200', '#b00d2e', '#995c00', '#0e6b73'],
      ['#1e66f5', '#2c6d24', '#7830c9', '#995c00', '#b00d2e']),
    curated('solarized-dark', '🌊', 'solarizedDark', true,
      ['#002b36', '#073642', '#0c4654', '#eee8d5', '#b9c4c2', '#8ea0a0', '#3ea1e6', '#62b6f0', '#175160', '#073642', '#a2be1a', '#39bfb2', '#93a1a1', '#4fa9eb', '#ee7db3', '#f0655d', '#d7a61d', '#95a4f0'],
      ['#3ea1e6', '#a2be1a', '#95a4f0', '#d7a61d', '#f0655d']),
    curated('gruvbox-dark', '🌲', 'gruvboxDark', true,
      ['#282828', '#1d2021', '#3c3836', '#ebdbb2', '#d5c4a1', '#a89984', '#83a598', '#8ec07c', '#504945', '#1d2021', '#fb6f5f', '#b8bb26', '#a89984', '#8ec07c', '#d3869b', '#fe8019', '#fabd2f', '#83a598'],
      ['#83a598', '#b8bb26', '#d3869b', '#fabd2f', '#fb6f5f'])
  ];

  var CURATED_BY_ID = {};
  CURATED_THEMES.forEach(function (theme) { CURATED_BY_ID[theme.id] = theme; });
  var ALL_THEME_IDS = CURATED_THEMES.map(function (theme) { return theme.id; }).concat(['custom']);

  function isThemeId(id) { return ALL_THEME_IDS.indexOf(id) !== -1; }

  function isSlotList(value) { return Array.isArray(value) && value.length === 3 && value.every(isThemeId); }

  var DEFAULT_SLOTS = isSlotList(config.defaultSlots) ? config.defaultSlots.slice() : ['light', 'dark', 'sepia'];

  /** Tema sin nada guardado: el que fije la app o, si no, el claro u oscuro del sistema. */
  function defaultThemeId(systemDark) {
    var fallback = systemDark ? 'dark' : 'light';
    return isThemeId(config.defaultTheme) ? config.defaultTheme : fallback;
  }

  function parseJson(raw) {
    var parsed = null;
    try { parsed = typeof raw === 'string' ? JSON.parse(raw) : null; } catch (_) { parsed = null; }
    return parsed;
  }

  /** Los 3 botones rápidos guardados, o los de por defecto si no son válidos. */
  function parseSlots(raw) {
    var parsed = parseJson(raw);
    return isSlotList(parsed) ? parsed : DEFAULT_SLOTS.slice();
  }

  /** Los 18 colores del Personalizado: de `input` solo se toman nombres de la lista con un color válido; lo demás, de `base`. */
  function sanitizeCustom(input, base) {
    var seed = base || CURATED_BY_ID[BASE_THEME].tokens;
    var source = input && typeof input === 'object' ? input : {};
    var out = {};
    CUSTOM_THEME_KEYS.forEach(function (k) {
      out[k] = normalizeHex(source[k]) || normalizeHex(seed[k]) || CURATED_BY_ID[BASE_THEME].tokens[k];
    });
    return out;
  }

  function parseCustom(raw) { return sanitizeCustom(parseJson(raw), null); }

  /** Descriptor de un tema (id, icono, clave de nombre, isDark y tokens), o null si no existe. */
  function describe(id, customColors) {
    var result = CURATED_BY_ID[id] || null;
    if (id === 'custom') {
      var colors = sanitizeCustom(customColors || state.custom, null);
      var dark = isDarkHex(colors['--bg-primary']);
      result = { id: 'custom', icon: '🎨', nameKey: 'custom', isDark: dark, tokens: buildTokens(colors, dark, dark ? GITHUB_DARK_ALERTS : GITHUB_LIGHT_ALERTS) };
    }
    return result;
  }

  function ruleFor(theme) {
    var lines = Object.keys(theme.tokens).map(function (k) { return '  ' + k + ': ' + theme.tokens[k] + ';'; });
    lines.push('  color-scheme: ' + (theme.isDark ? 'dark' : 'light') + ';');
    return ':root[data-theme="' + theme.id + '"] {\n' + lines.join('\n') + '\n}';
  }

  /** Hoja completa: una regla por tema, más la del Personalizado ya validado. */
  function buildThemeCss(customColors) {
    return CURATED_THEMES.concat([describe('custom', customColors)]).map(ruleFor).join('\n');
  }

  // ─── Estado en la ventana ──────────────────────────────────────────────────
  var state = { theme: BASE_THEME, slots: DEFAULT_SLOTS.slice(), custom: null };
  var listeners = [];
  var listening = false;

  function storageGet(key) {
    var value = null;
    try { value = root.localStorage.getItem(key); } catch (_) { value = null; }
    return value;
  }

  function storageSet(key, value) {
    try { root.localStorage.setItem(key, value); } catch (_) { /* sin almacenamiento: solo esta sesión */ }
  }

  function systemQuery() {
    return typeof root.matchMedia === 'function' ? root.matchMedia('(prefers-color-scheme: dark)') : null;
  }

  function loadState() {
    var stored = storageGet(STORAGE_KEY);
    var query = systemQuery();
    state.theme = isThemeId(stored) ? stored : defaultThemeId(Boolean(query && query.matches));
    state.slots = parseSlots(storageGet(SLOTS_KEY));
    state.custom = parseCustom(storageGet(CUSTOM_KEY));
  }

  function applyDom() {
    var doc = root.document;
    var sheet = doc.getElementById('theme-tokens');
    if (!sheet) {
      sheet = doc.createElement('style');
      sheet.id = 'theme-tokens';
      var head = doc.head || doc.documentElement;
      head.insertBefore(sheet, head.firstChild);
    }
    sheet.textContent = buildThemeCss(state.custom);
    doc.documentElement.setAttribute('data-theme', state.theme);
  }

  function refresh() {
    applyDom();
    listeners.slice().forEach(function (fn) {
      try { fn(state.theme); } catch (error) { console.warn('DBVThemes:', error); }
    });
  }

  function reload() {
    loadState();
    refresh();
  }

  function getTheme() { return state.theme; }
  function getSlots() { return state.slots.slice(); }
  function getCustom() { return Object.assign({}, state.custom); }
  function isDark(id) { return (describe(id || state.theme) || CURATED_BY_ID[BASE_THEME]).isDark; }

  /** Activa un tema y lo guarda; un id desconocido no cambia nada. */
  function setTheme(id) {
    if (isThemeId(id)) {
      state.theme = id;
      storageSet(STORAGE_KEY, id);
      refresh();
    }
    return state.theme;
  }

  /** Asigna un tema a uno de los 3 botones rápidos (0 a 2). */
  function setSlot(index, id) {
    if (index >= 0 && index <= 2 && isThemeId(id)) {
      state.slots[index] = id;
      storageSet(SLOTS_KEY, JSON.stringify(state.slots));
      refresh();
    }
    return getSlots();
  }

  /** Cambia colores del Personalizado y lo activa. */
  function setCustom(colors) {
    state.custom = sanitizeCustom(colors, state.custom);
    storageSet(CUSTOM_KEY, JSON.stringify(state.custom));
    return setTheme('custom');
  }

  /** «Copiar y activar»: el Personalizado toma la paleta de un tema curado. */
  function copyToCustom(id) {
    return setCustom((CURATED_BY_ID[id] || CURATED_BY_ID[BASE_THEME]).tokens);
  }

  /** Avisa de cada cambio de tema, botones o colores. Devuelve la función para dejar de escuchar. */
  function onChange(fn) {
    listeners.push(fn);
    return function () { listeners = listeners.filter(function (item) { return item !== fn; }); };
  }

  /** Carga lo guardado, lo aplica y escucha a las demás ventanas y al sistema. */
  function boot() {
    reload();
    if (!listening) {
      listening = true;
      root.addEventListener('storage', function (event) {
        if ([STORAGE_KEY, SLOTS_KEY, CUSTOM_KEY, null].indexOf(event.key) !== -1) reload();
      });
      var query = systemQuery();
      if (query && query.addEventListener) query.addEventListener('change', function () { if (!isThemeId(storageGet(STORAGE_KEY))) reload(); });
    }
  }

  root.DBVThemes = {
    STORAGE_KEY: STORAGE_KEY,
    SLOTS_KEY: SLOTS_KEY,
    CUSTOM_KEY: CUSTOM_KEY,
    CUSTOM_THEME_KEYS: CUSTOM_THEME_KEYS.slice(),
    CURATED_THEMES: CURATED_THEMES,
    ALL_THEME_IDS: ALL_THEME_IDS.slice(),
    normalizeHex: normalizeHex,
    contrastRatio: contrastRatio,
    defaultThemeId: defaultThemeId,
    parseSlots: parseSlots,
    sanitizeCustom: sanitizeCustom,
    parseCustom: parseCustom,
    describe: describe,
    buildThemeCss: buildThemeCss,
    boot: boot,
    getTheme: getTheme,
    getSlots: getSlots,
    getCustom: getCustom,
    isDark: isDark,
    setTheme: setTheme,
    setSlot: setSlot,
    setCustom: setCustom,
    copyToCustom: copyToCustom,
    onChange: onChange
  };
  if (root.document) boot();
})(globalThis);
