// =============================================================================
// DBV Unreal AI — Tests de la configuración propia del menú «Temas y colores»
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-138

import { readdirSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { beforeEach, describe, expect, it } from 'vitest';

const read = (file) => readFileSync(resolve(process.cwd(), file), 'utf8');
const OWN = ['--ai-local', '--ai-cloud', '--ai-agent', '--cost', '--unreal-online', '--unreal-needs-prep', '--unreal-offline', '--action-modify'];
const STATUS = ['--status-ok', '--status-warn', '--status-warning', '--status-error'];

/** Los módulos como los carga la ventana, en el orden de `index.html`. */
function boot() {
  const scope = { document, localStorage, addEventListener: () => {}, matchMedia: () => ({ matches: false }) };
  for (const file of ['themeConfig.js', 'themes.js', 'themeStrings.js']) new Function('globalThis', read(`src/theme/${file}`))(scope);
  return scope;
}

/** Hojas y módulos propios (sin `vendor/`). */
function sources(dir = resolve(process.cwd(), 'src')) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return entry.name === 'vendor' ? [] : sources(path);
    return /\.(css|js|html)$/.test(entry.name) ? [path] : [];
  });
}

beforeEach(() => localStorage.clear());

describe('configuración de temas de la app (REQ-138)', () => {
  it('quien tenía Claro, Oscuro o Sepia conserva su tema @spec REQ-138', () => {
    for (const id of ['light', 'dark', 'sepia']) {
      localStorage.setItem('dbv-unreal-ai:theme', id);
      expect(boot().DBVThemes.getTheme()).toBe(id);
    }
  });

  it('los 11 temas definen todos los colores propios @spec REQ-138', () => {
    const { DBVThemes } = boot();
    expect(DBVThemes.ALL_THEME_IDS).toHaveLength(11);
    for (const id of DBVThemes.ALL_THEME_IDS) {
      for (const token of OWN) expect(DBVThemes.describe(id).tokens[token], `${id} ${token}`).toMatch(/^#[0-9a-f]{6}$/);
    }
  });

  it('los colores propios y de estado se leen (WCAG AA) sobre los tres fondos de cada tema @spec REQ-138', () => {
    const { DBVThemes } = boot();
    for (const { id, tokens } of DBVThemes.CURATED_THEMES) {
      for (const token of [...OWN, ...STATUS]) {
        for (const bg of ['--bg-primary', '--bg-secondary', '--bg-tertiary']) {
          expect(DBVThemes.contrastRatio(tokens[token], tokens[bg]), `${id} ${token} sobre ${bg}`).toBeGreaterThanOrEqual(4.5);
        }
      }
    }
  });

  it('ninguna variable CSS que se usa queda sin definir al quitar las paletas de styles.css @spec REQ-138', () => {
    const texts = sources().map((file) => readFileSync(file, 'utf8'));
    const defined = new Set(Object.keys(boot().DBVThemes.describe('dark').tokens));
    for (const text of texts) for (const match of text.matchAll(/(--[a-z0-9-]+)\s*:|setProperty\('(--[a-z0-9-]+)'/g)) defined.add(match[1] ?? match[2]);
    const used = new Set(texts.flatMap((text) => [...text.matchAll(/var\((--[a-z0-9-]+)\)/g)].map((match) => match[1])));
    expect([...used].filter((name) => !defined.has(name))).toEqual([]);
  });

  it('el diálogo está entero en chino: los nombres propios de los temas no se traducen @spec REQ-138', () => {
    const { DBVThemeStrings } = boot();
    const names = ['nord', 'dracula', 'catppuccinMocha', 'catppuccinLatte', 'solarizedDark', 'gruvboxDark'];
    const missing = Object.keys(DBVThemeStrings.STRINGS.en).filter((key) => !DBVThemeStrings.STRINGS['zh-CN'][key]);
    expect(missing.sort()).toEqual(names.sort());
    expect(DBVThemeStrings.text('zh-CN', 'dialogTitle')).toBe('主题与颜色');
  });
});
