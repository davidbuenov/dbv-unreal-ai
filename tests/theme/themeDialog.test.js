// =============================================================================
// dbv-tauri-starter — Tests del diálogo «Temas y colores»
// Copyright (c) 2026 David Bueno Vallejo
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// CANÓNICO: se lleva a cada app con `scripts/sync-ai.mjs`. No depende de la configuración de ninguna app.
//
// @spec RF-11

import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { beforeEach, describe, expect, it } from 'vitest';

const source = (name) => readFileSync(resolve(process.cwd(), 'src/theme', name), 'utf8');
const SOURCES = ['themes.js', 'themeStrings.js', 'themeDialog.js'].map(source);

let lang;
let scope;
let dialog;
let quick;
let opener;

beforeEach(() => {
  localStorage.clear();
  document.body.innerHTML = '<button id="abrir"></button><div id="rapidos"></div>';
  opener = document.getElementById('abrir');
  quick = document.getElementById('rapidos');
  lang = 'es';
  scope = { document, localStorage, addEventListener: () => {} };
  for (const src of SOURCES) new Function('globalThis', src)(scope);
  dialog = scope.DBVThemeDialog.create({ getLang: () => lang, quickHost: quick });
});

const $ = (selector) => document.querySelector(selector);
const theme = () => scope.DBVThemes.getTheme();
const press = (key, extra) => document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...extra }));
function open() {
  opener.focus();
  dialog.open();
}
function fire(node, type, value) {
  node.value = value;
  node.dispatchEvent(new Event(type, { bubbles: true }));
}

describe('textos', () => {
  it('español e inglés tienen las mismas claves', () => {
    const { es, en } = scope.DBVThemeStrings.STRINGS;
    expect(Object.keys(es).sort()).toEqual(Object.keys(en).sort());
  });

  it('hay un texto para cada tema y cada color', () => {
    const { DBVThemes: T, DBVThemeStrings: S } = scope;
    for (const key of [...T.ALL_THEME_IDS.map((id) => T.describe(id).nameKey), ...T.CUSTOM_THEME_KEYS.map((k) => `var.${k.slice(2)}`)]) {
      expect(S.STRINGS.es[key], key).toBeTruthy();
    }
  });

  it('un idioma de la app se añade por configuración, y lo que le falte sale en inglés', () => {
    const own = { DBV_THEME_CONFIG: { strings: { fr: { close: 'Fermer' } } } };
    new Function('globalThis', SOURCES[1])(own);
    expect(own.DBVThemeStrings.text('fr', 'close')).toBe('Fermer');
    expect(own.DBVThemeStrings.text('fr', 'dark')).toBe(own.DBVThemeStrings.STRINGS.en.dark);
  });

  it('si la app cambia de idioma con el diálogo abierto, cambia también', () => {
    open();
    const before = $('.dbv-theme__title').textContent;
    lang = 'en';
    document.dispatchEvent(new CustomEvent('dbv-lang-changed'));
    expect($('.dbv-theme__title').textContent).not.toBe(before);
  });
});

describe('botones rápidos', () => {
  it('activan su tema y marcan el que está puesto', () => {
    quick.children[2].click();
    expect(theme()).toBe('sepia');
    expect([...quick.children].map((b) => b.getAttribute('aria-pressed'))).toEqual(['false', 'false', 'true']);
  });

  it('se reasignan desde el diálogo', () => {
    open();
    fire($('[data-focus-key="slot-0"]'), 'change', 'dracula');
    quick.children[0].click();
    expect(theme()).toBe('dracula');
  });
});

describe('diálogo', () => {
  it('una tarjeta activa su tema, que queda marcado', () => {
    open();
    $('[data-theme-id="nord"]').click();
    expect(theme()).toBe('nord');
    expect($('[aria-checked="true"]').dataset.themeId).toBe('nord');
  });

  it('las tarjetas se recorren con flechas, Inicio y Fin, sin perder el foco', () => {
    open();
    press('Home');
    expect(theme()).toBe('dark');
    press('ArrowLeft');
    expect(theme()).toBe('custom');
    press('ArrowRight');
    press('ArrowDown');
    expect(theme()).toBe('light');
    press('End');
    expect(document.activeElement.dataset.themeId).toBe('custom');
  });

  it('«Copiar y activar» lleva la paleta al Personalizado', () => {
    open();
    $('[data-focus-key="clone-from"]').value = 'gruvbox-dark';
    $('[data-focus-key="clone-apply"]').click();
    expect(theme()).toBe('custom');
    expect(scope.DBVThemes.getCustom()['--bg-primary']).toBe('#282828');
  });

  it('editar un color lo aplica sin cerrar el selector, y avisa si no se lee', () => {
    open();
    const input = $('[data-token="--text-primary"]');
    fire(input, 'input', '#0d1117');
    expect(input.isConnected).toBe(true);
    expect(theme()).toBe('custom');
    expect($('.dbv-theme__contrast').className).toContain('is-low');
    expect($('.dbv-theme__contrast').textContent).toContain('1.0');
    fire(input, 'change', '#0d1117');
    expect($('[aria-checked="true"]').dataset.themeId).toBe('custom');
  });

  it('Escape y ✕ cierran y devuelven el foco; abrir dos veces no duplica nada', () => {
    open();
    dialog.open();
    expect(document.querySelectorAll('.dbv-theme')).toHaveLength(1);
    press('Escape');
    expect(dialog.isOpen()).toBe(false);
    expect(document.activeElement).toBe(opener);
    open();
    $('.dbv-theme__close').click();
    expect(dialog.isOpen()).toBe(false);
  });

  it('el tabulador no sale del diálogo', () => {
    open();
    $('.dbv-theme__close').focus();
    press('Tab', { shiftKey: true });
    expect(document.activeElement.dataset.token).toBe('--code-operator');
    press('Tab');
    expect(document.activeElement).toBe($('.dbv-theme__close'));
  });
});
