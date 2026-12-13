// =============================================================================
// DBV Unreal AI — Tests: accesibilidad básica de la web (@spec REQ-145)
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
// @vitest-environment jsdom
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const PAGES = ['docs/index.html', 'docs/en/index.html', 'docs/privacidad.html', 'docs/privacy.html'];
const load = (path) => new DOMParser().parseFromString(readFileSync(path, 'utf8'), 'text/html');

describe.each(PAGES)('%s', (path) => {
  const page = load(path);

  it('el primer enlace salta al contenido', () => {
    const skip = page.querySelector('a');
    expect(skip.className).toBe('skip-link');
    expect(page.querySelector(`main${skip.getAttribute('href')}`)).not.toBeNull();
  });

  it('los encabezados no se saltan niveles', () => {
    const levels = [...page.querySelectorAll('h1, h2, h3, h4, h5, h6')].map((node) => Number(node.tagName[1]));
    expect(levels[0]).toBe(1);
    levels.slice(1).forEach((level, i) => expect(level - levels[i], `encabezado ${i + 2}`).toBeLessThanOrEqual(1));
  });

  it('toda imagen tiene alt y ninguna un src vacío; los enlaces internos existen', () => {
    for (const img of page.querySelectorAll('img')) {
      expect(img.hasAttribute('alt')).toBe(true);
      expect(img.getAttribute('src')).not.toBe('');
    }
    for (const link of page.querySelectorAll('a[href^="#"]')) expect(page.querySelector(link.getAttribute('href')), link.getAttribute('href')).not.toBeNull();
  });
});

it('el compromiso de accesibilidad está en los dos idiomas', () => {
  for (const path of PAGES.slice(0, 2)) expect(load(path).querySelectorAll('#accessibility li')).toHaveLength(4);
});
