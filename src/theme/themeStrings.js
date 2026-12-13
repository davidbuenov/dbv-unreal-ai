// =============================================================================
// dbv-tauri-starter — Menú «Temas y colores»: textos
// Copyright (c) 2026 David Bueno Vallejo
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// CANÓNICO: se cambia en dbv-tauri-starter y se lleva a cada app con `scripts/sync-ai.mjs`.
// Otro idioma: se añade en `strings` de `themeConfig.js` con estas mismas claves; lo que falte sale en inglés.
(function (root) {
  'use strict';

  var STRINGS = {
    es: {
      'light': 'Claro',
      'dark': 'Oscuro',
      'sepia': 'Sepia',
      'highContrast': 'Alto contraste',
      'nord': 'Nord',
      'dracula': 'Dracula',
      'catppuccinMocha': 'Catppuccin Mocha',
      'catppuccinLatte': 'Catppuccin Latte',
      'solarizedDark': 'Solarized Dark',
      'gruvboxDark': 'Gruvbox Dark',
      'custom': 'Personalizado',
      'quickGroup': 'Temas rápidos',
      'dialogTitle': 'Temas y colores',
      'curatedHeading': 'Temas disponibles',
      'slotsHeading': 'Botones rápidos de la cabecera',
      'slotLabel': 'Botón {n}',
      'customHeading': 'Tema personalizado',
      'cloneFrom': 'Copiar paleta desde',
      'applyClone': 'Copiar y activar',
      'contrastOk': 'Contraste {ratio}:1 (WCAG AA correcto)',
      'contrastLow': 'Contraste {ratio}:1: por debajo de 4,5:1, el texto puede costar de leer',
      'var.bg-primary': 'Fondo principal',
      'var.bg-secondary': 'Fondo secundario',
      'var.bg-tertiary': 'Fondo terciario',
      'var.text-primary': 'Texto principal',
      'var.text-secondary': 'Texto secundario',
      'var.text-muted': 'Texto atenuado',
      'var.accent': 'Acento',
      'var.accent-hover': 'Acento al pasar',
      'var.border': 'Borde',
      'var.code-bg': 'Fondo de código',
      'var.code-keyword': 'Código: palabra clave',
      'var.code-string': 'Código: cadena',
      'var.code-comment': 'Código: comentario',
      'var.code-function': 'Código: función',
      'var.code-number': 'Código: número',
      'var.code-tag': 'Código: etiqueta',
      'var.code-class': 'Código: clase',
      'var.code-operator': 'Código: operador',
      'close': 'Cerrar',
    },
    en: {
      'light': 'Light',
      'dark': 'Dark',
      'sepia': 'Sepia',
      'highContrast': 'High contrast',
      'nord': 'Nord',
      'dracula': 'Dracula',
      'catppuccinMocha': 'Catppuccin Mocha',
      'catppuccinLatte': 'Catppuccin Latte',
      'solarizedDark': 'Solarized Dark',
      'gruvboxDark': 'Gruvbox Dark',
      'custom': 'Custom',
      'quickGroup': 'Quick themes',
      'dialogTitle': 'Themes and colors',
      'curatedHeading': 'Available themes',
      'slotsHeading': 'Header quick buttons',
      'slotLabel': 'Button {n}',
      'customHeading': 'Custom theme',
      'cloneFrom': 'Copy palette from',
      'applyClone': 'Copy and activate',
      'contrastOk': 'Contrast {ratio}:1 (WCAG AA OK)',
      'contrastLow': 'Contrast {ratio}:1: below 4.5:1, text may be hard to read',
      'var.bg-primary': 'Main background',
      'var.bg-secondary': 'Secondary background',
      'var.bg-tertiary': 'Tertiary background',
      'var.text-primary': 'Main text',
      'var.text-secondary': 'Secondary text',
      'var.text-muted': 'Muted text',
      'var.accent': 'Accent',
      'var.accent-hover': 'Accent on hover',
      'var.border': 'Border',
      'var.code-bg': 'Code background',
      'var.code-keyword': 'Code: keyword',
      'var.code-string': 'Code: string',
      'var.code-comment': 'Code: comment',
      'var.code-function': 'Code: function',
      'var.code-number': 'Code: number',
      'var.code-tag': 'Code: tag',
      'var.code-class': 'Code: class',
      'var.code-operator': 'Code: operator',
      'close': 'Close',
    },
  };

  var extra = (root.DBV_THEME_CONFIG && root.DBV_THEME_CONFIG.strings) || {};
  Object.keys(extra).forEach(function (lang) { STRINGS[lang] = Object.assign({}, STRINGS[lang], extra[lang]); });

  /** Texto de `key` en `lang` (vale `es` o `es-ES`), con los `{marcadores}` de `vars` sustituidos. */
  function text(lang, key, vars) {
    var code = String(lang || 'en');
    var dict = STRINGS[code] || STRINGS[code.slice(0, 2)] || STRINGS.en;
    var result = dict[key] || STRINGS.en[key] || key;
    Object.keys(vars || {}).forEach(function (name) { result = result.replace('{' + name + '}', String(vars[name])); });
    return result;
  }

  root.DBVThemeStrings = { STRINGS: STRINGS, text: text };
})(globalThis);
