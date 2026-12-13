// =============================================================================
// dbv-tauri-starter — Tests del catálogo de temas
// Copyright (c) 2026 David Bueno Vallejo
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// CANÓNICO: se lleva a cada app con `scripts/sync-ai.mjs`. No depende de la configuración de ninguna app.
//
// @spec RF-10, RF-13

import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { beforeEach, describe, expect, it } from 'vitest';

const SRC = readFileSync(resolve(process.cwd(), 'src/theme/themes.js'), 'utf8');

/** Arranca `themes.js` como en una ventana recién abierta, con sus propios oyentes de `storage` y del sistema. */
function boot({ config, systemDark = false } = {}) {
  document.getElementById('theme-tokens')?.remove();
  document.documentElement.removeAttribute('data-theme');
  const on = {};
  const media = { matches: systemDark, addEventListener: (_, fn) => { on.system = fn; } };
  const scope = {
    DBV_THEME_CONFIG: config, document, localStorage,
    matchMedia: () => media,
    addEventListener: (name, fn) => { on[name] = fn; },
  };
  new Function('globalThis', SRC)(scope);
  return { themes: scope.DBVThemes, on, media };
}

const css = () => document.getElementById('theme-tokens').textContent;
const active = () => document.documentElement.getAttribute('data-theme');
const T = boot().themes;
const ratio = (tokens, fg, bg) => T.contrastRatio(tokens[fg], tokens[bg]);

beforeEach(() => localStorage.clear());

describe('catálogo', () => {
  it('son los 10 curados, en su orden, más Personalizado', () => {
    expect(T.ALL_THEME_IDS).toEqual(['dark', 'light', 'sepia', 'high-contrast', 'nord', 'dracula', 'catppuccin-mocha', 'catppuccin-latte', 'solarized-dark', 'gruvbox-dark', 'custom']);
  });

  it('el Personalizado tiene 18 colores editables', () => {
    expect(T.CUSTOM_THEME_KEYS).toHaveLength(18);
  });

  // WCAG 2.2 AA: 4,5:1 en todo texto (1.4.3) y 3:1 en lo que delimita un control y en el foco (1.4.11).
  const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
  const tint = (color, ground) => `#${rgb(ground).map((v, i) => Math.round(v + (rgb(color)[i] - v) * 0.15).toString(16).padStart(2, '0')).join('')}`;
  for (const id of T.ALL_THEME_IDS) {
    it(`${id}: todos los colores valen y cumplen WCAG AA`, () => {
      const { tokens } = T.describe(id);
      for (const key of T.CUSTOM_THEME_KEYS) expect(tokens[key], key).toMatch(/^#[0-9a-f]{6}$/);
      for (const bg of ['--bg-primary', '--bg-secondary', '--bg-tertiary']) {
        expect(ratio(tokens, '--text-primary', bg), `texto sobre ${bg}`).toBeGreaterThanOrEqual(4.5);
        expect(ratio(tokens, '--text-secondary', bg), `secundario sobre ${bg}`).toBeGreaterThanOrEqual(4.5);
        expect(ratio(tokens, '--text-muted', bg), `apagado sobre ${bg}`).toBeGreaterThanOrEqual(4.5);
        expect(ratio(tokens, '--accent-text', bg), `enlace sobre ${bg}`).toBeGreaterThanOrEqual(4.5);
        expect(ratio(tokens, '--control-border', bg), `borde de un campo sobre ${bg}`).toBeGreaterThanOrEqual(3);
        expect(ratio(tokens, '--accent', bg), `foco sobre ${bg}`).toBeGreaterThanOrEqual(3);
      }
      for (const key of T.CUSTOM_THEME_KEYS.filter((k) => /^--code-(?!bg)/.test(k))) {
        expect(ratio(tokens, key, '--code-bg'), key).toBeGreaterThanOrEqual(4.5);
      }
      const badges = ['--status-ok', '--status-warn', '--status-warning', '--status-error', '--alert-note', '--alert-tip', '--alert-important', '--alert-warning', '--alert-caution', '--accent-text'];
      for (const key of badges) {
        for (const bg of ['--bg-primary', '--bg-secondary']) {
          expect(ratio(tokens, key, bg), `${key} sobre ${bg}`).toBeGreaterThanOrEqual(4.5);
          expect(T.contrastRatio(tokens[key], tint(tokens[key], tokens[bg])), `distintivo ${key} en ${bg}`).toBeGreaterThanOrEqual(4.5);
        }
      }
      for (const button of ['--accent', '--accent-hover']) expect(ratio(tokens, '--on-accent', button), `botón principal ${button}`).toBeGreaterThanOrEqual(4.5);
    });
  }
});

describe('arranque', () => {
  it('sin nada guardado sigue al sistema, y no lo guarda', () => {
    boot({ systemDark: true });
    expect(active()).toBe('dark');
    boot({ systemDark: false });
    expect(active()).toBe('light');
    expect(localStorage.length).toBe(0);
  });

  it('si el sistema cambia, cambia con él; pero no si ya se eligió un tema', () => {
    const { themes, on, media } = boot();
    media.matches = true;
    on.system();
    expect(active()).toBe('dark');
    themes.setTheme('sepia');
    on.system();
    expect(active()).toBe('sepia');
  });

  it('la app puede fijar tema, botones, claves y variables propias', () => {
    localStorage.setItem('mi-app:botones', JSON.stringify(['nord', 'light', 'custom']));
    const config = { defaultTheme: 'nord', storageKey: 'mi-app:tema', slotsKey: 'mi-app:botones', extraTokens: (t) => ({ '--mi-color': t['--accent'] }) };
    const { themes } = boot({ config });
    expect(active()).toBe('nord');
    expect(themes.getSlots()).toEqual(['nord', 'light', 'custom']);
    expect(css()).toContain('--mi-color: #88c0d0;');
    themes.setTheme('dracula');
    expect(localStorage.getItem('mi-app:tema')).toBe('dracula');
  });

  it('lo elegido se conserva al volver a abrir', () => {
    const { themes } = boot();
    themes.setSlot(1, 'dracula');
    themes.copyToCustom('nord');
    themes.setCustom({ '--accent': '#ABCDEF' });
    const again = boot().themes;
    expect(again.getTheme()).toBe('custom');
    expect(again.getSlots()).toEqual(['light', 'dracula', 'sepia']);
    expect(again.getCustom()).toMatchObject({ '--bg-primary': '#2e3440', '--accent': '#abcdef' });
  });

  it('un cambio en otra ventana llega a esta; el de otra clave no hace nada', () => {
    const { themes, on } = boot();
    localStorage.setItem(themes.STORAGE_KEY, 'dracula');
    on.storage({ key: 'otra-cosa' });
    expect(active()).toBe('light');
    on.storage({ key: themes.STORAGE_KEY });
    expect(active()).toBe('dracula');
  });

  it('los colores que elige quien lo usa no se cambian, aunque se lean mal; los que se deducen de ellos, sí', () => {
    const { themes } = boot();
    themes.setCustom({ '--bg-primary': '#ffffff', '--bg-secondary': '#ffffff', '--bg-tertiary': '#ffffff', '--text-muted': '#dddddd', '--accent': '#ffcc00' });
    const { tokens } = themes.describe('custom');
    expect(tokens['--text-muted']).toBe('#dddddd');
    expect(tokens['--accent']).toBe('#ffcc00');
    expect(T.contrastRatio(tokens['--accent-text'], '#ffffff')).toBeGreaterThanOrEqual(4.5);
  });

  it('no pone estilos en línea en <html>, que ganarían a los de impresión', () => {
    boot().themes.setTheme('nord');
    expect(document.documentElement.getAttribute('style')).toBeNull();
  });
});

describe('valores guardados que no valen', () => {
  it('el Personalizado solo admite colores, y solo de los 18 nombres', () => {
    localStorage.setItem('dbv-theme-custom', JSON.stringify({
      '--bg-primary': 'red;} body{display:none', '--accent': 'url(https://evil.example/x)', '--otro': '#123456', '--border': '#ABC',
    }));
    const { themes } = boot();
    expect(themes.getCustom()).toMatchObject({ '--bg-primary': '#0d1117', '--accent': '#58a6ff', '--border': '#aabbcc' });
    expect(Object.keys(themes.getCustom())).toEqual(T.CUSTOM_THEME_KEYS);
    expect(css()).not.toMatch(/evil|display|--otro/);
  });

  it('un tema, unos botones o un JSON que no valen se ignoran', () => {
    localStorage.setItem('dbv-theme', 'x"] {} *');
    localStorage.setItem('dbv-theme-slots', '["nord","nope","dark"]');
    localStorage.setItem('dbv-theme-custom', '{roto');
    const { themes } = boot();
    expect(active()).toBe('light');
    expect(themes.getSlots()).toEqual(['light', 'dark', 'sepia']);
    expect(themes.setTheme('__proto__')).toBe('light');
    expect(themes.setSlot(3, 'dark')).toHaveLength(3);
  });
});
