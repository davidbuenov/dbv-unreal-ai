// =============================================================================
// DBV Unreal AI — Menú «Temas y colores»: lo propio de esta app
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-138
//
// NO es canónico: `scripts/sync-ai.mjs` de dbv-tauri-starter nunca lo toca. Se carga antes que `themes.js`.
(function (root) {
  'use strict';

  /** Contraste mínimo de un color que se usa como texto (WCAG AA). */
  var MIN_CONTRAST = 4.5;
  var TINT = 0.14;
  var STATUS_KEYS = ['--status-ok', '--status-warn', '--status-warning', '--status-error'];

  function channels(hex) {
    return [1, 3, 5].map(function (i) { return parseInt(hex.slice(i, i + 2), 16); });
  }

  function luminance(rgb) {
    var c = rgb.map(function (value) {
      var v = value / 255;
      return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
    });
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
  }

  function contrast(a, b) {
    var l1 = luminance(a);
    var l2 = luminance(b);
    return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
  }

  function toHex(rgb) {
    return '#' + rgb.map(function (v) { return ('0' + v.toString(16)).slice(-2); }).join('');
  }

  /** El fondo de un distintivo o un aviso: `color` al 14 % sobre `ground`, como en `styles.css`. */
  function tinted(color, ground) {
    return ground.map(function (v, i) { return Math.round(v + (color[i] - v) * TINT); });
  }

  /**
   * `color` aclarado (tema oscuro) u oscurecido (tema claro) lo justo para leerse sobre todos los `backgrounds` y
   * sobre sí mismo rebajado encima de los `tintedGrounds`.
   */
  function legible(color, backgrounds, isDark, tintedGrounds) {
    var start = channels(color);
    var target = isDark ? 255 : 0;
    var grounds = backgrounds.map(channels);
    var tints = (tintedGrounds || []).map(channels);
    var current = start;
    function unreadable() {
      return grounds.concat(tints.map(function (bg) { return tinted(current, bg); }))
        .some(function (bg) { return contrast(current, bg) < MIN_CONTRAST; });
    }
    for (var step = 1; step <= 20 && unreadable(); step += 1) {
      current = start.map(function (v) { return Math.round(v + ((target - v) * step) / 20); });
    }
    return toHex(current);
  }

  /**
   * Colores con significado propio (DESIGN.md), deducidos de los del tema para que existan en los 11.
   * También ajusta los de estado: aquí son texto sobre tarjetas, y en Sepia los del catálogo no llegan a AA.
   */
  function extraTokens(tokens, isDark) {
    var sources = {
      '--ai-local': tokens['--status-ok'],
      '--ai-cloud': tokens['--status-warn'],
      '--ai-agent': tokens['--alert-important'],
      '--cost': tokens['--code-class'],
      '--unreal-online': tokens['--status-ok'],
      '--unreal-needs-prep': tokens['--status-warn'],
      '--unreal-offline': tokens['--text-muted'],
      '--accent-text': tokens['--accent'],
      '--action-modify': isDark ? '#f0883e' : '#bc4c00',
    };
    STATUS_KEYS.forEach(function (key) { sources[key] = tokens[key]; });
    var backgrounds = [tokens['--bg-primary'], tokens['--bg-secondary'], tokens['--bg-tertiary']];
    var result = {};
    // Los distintivos y avisos van sobre la página o una tarjeta, no sobre el tercer fondo (botones).
    var cards = backgrounds.slice(0, 2);
    Object.keys(sources).forEach(function (key) { result[key] = legible(sources[key], backgrounds, isDark, cards); });
    // El texto apagado es un color de la paleta: se lee sobre los tres fondos, pero nunca lleva distintivo.
    result['--text-muted'] = legible(tokens['--text-muted'], backgrounds, isDark);
    Object.keys(tokens).filter(function (key) { return /^--code-(?!bg)/.test(key); })
      .forEach(function (key) { result[key] = legible(tokens[key], [tokens['--code-bg']], isDark); });
    return result;
  }

  root.DBV_THEME_CONFIG = {
    // La clave de siempre: quien tenía Claro, Oscuro o Sepia lo conserva.
    storageKey: 'dbv-unreal-ai:theme',
    extraTokens: extraTokens,
    strings: {
      'zh-CN': {
        'light': '浅色',
        'dark': '深色',
        'sepia': '棕褐色',
        'highContrast': '高对比度',
        'custom': '自定义',
        'quickGroup': '快捷主题',
        'dialogTitle': '主题与颜色',
        'curatedHeading': '可用主题',
        'slotsHeading': '标题栏快捷按钮',
        'slotLabel': '按钮 {n}',
        'customHeading': '自定义主题',
        'cloneFrom': '复制配色自',
        'applyClone': '复制并启用',
        'contrastOk': '对比度 {ratio}:1（符合 WCAG AA）',
        'contrastLow': '对比度 {ratio}:1：低于 4.5:1，文字可能难以阅读',
        'var.bg-primary': '主背景',
        'var.bg-secondary': '次背景',
        'var.bg-tertiary': '第三背景',
        'var.text-primary': '主文字',
        'var.text-secondary': '次文字',
        'var.text-muted': '弱化文字',
        'var.accent': '强调色',
        'var.accent-hover': '悬停强调色',
        'var.border': '边框',
        'var.code-bg': '代码背景',
        'var.code-keyword': '代码：关键字',
        'var.code-string': '代码：字符串',
        'var.code-comment': '代码：注释',
        'var.code-function': '代码：函数',
        'var.code-number': '代码：数字',
        'var.code-tag': '代码：标签',
        'var.code-class': '代码：类',
        'var.code-operator': '代码：运算符',
        'close': '关闭',
      },
    },
  };
})(globalThis);
