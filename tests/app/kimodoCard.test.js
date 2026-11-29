// =============================================================================
// DBV Unreal AI — Tests de la sección Kimodo de la vista Proyecto
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { beforeAll, describe, expect, it, vi } from 'vitest';
import { APP_TRANSLATIONS } from '../../src/app/translations.js';
import { KIMODO_LINKS, kimodoCard, kimodoGuide } from '../../src/app/kimodoCard.js';

beforeAll(() => {
  window.DBV_I18N.register(APP_TRANSLATIONS);
  window.DBV_I18N.setLang('es');
});

const ready = { state: 'ready', engineOk: true, engineHasPlugins: true, enabled: true, mounted: true, tokenPresent: true, liveUpdates: true };

describe('Kimodo en la vista Proyecto (REQ-132)', () => {
  it('en la 5.8.4 queda plegada y explica que allí se importa @spec REQ-132', () => {
    const card = kimodoCard({ state: 'not_ue59' });
    expect(card.tagName).toBe('DETAILS');
    expect(card.querySelector('ul.checklist')).toBeNull();
    expect(card.textContent).toMatch(/5\.9/);
  });

  it('sin token abre la guía; lista y paso del token sin mostrar ningún valor @spec REQ-132', () => {
    const card = kimodoCard({ ...ready, state: 'no_token', tokenPresent: false }, { connected: true });
    const guide = card.querySelector('details.kimodo-guide');
    expect(guide.hasAttribute('open')).toBe(true);
    expect(card.querySelectorAll('ul.checklist li')).toHaveLength(5);
    expect(card.querySelectorAll('.check-fail')).toHaveLength(1);
    expect(card.textContent).not.toMatch(/hf_[A-Za-z0-9]{8,}/);
  });

  it('la guía tiene los 5 pasos, los enlaces de Hugging Face y la captura de Live Updates @spec REQ-132', () => {
    const guide = kimodoGuide();
    expect(guide.querySelectorAll('ol > li')).toHaveLength(5);
    const hrefs = [...guide.querySelectorAll('a')].map((a) => a.getAttribute('href'));
    for (const url of [KIMODO_LINKS.llama, KIMODO_LINKS.gated, KIMODO_LINKS.kimodo, KIMODO_LINKS.tokens]) expect(hrefs).toContain(url);
    expect(guide.querySelector('img').getAttribute('src')).toBe('assets/help/kimodo-live-updates.png');
    expect(guide.textContent).toMatch(/PENDING/);
  });

  it('los enlaces se abren en el navegador del sistema @spec REQ-132', () => {
    const openUrl = vi.fn();
    window.__TAURI__ = { opener: { openUrl } };
    kimodoGuide().querySelector('a').click();
    expect(openUrl).toHaveBeenCalledWith(KIMODO_LINKS.llama);
    delete window.__TAURI__;
  });

  it('«Preparar con Kimodo» solo aparece si falta activarlo, y sin conectar avisa de que falta comprobar @spec REQ-132', () => {
    const prepare = vi.fn();
    const notEnabled = kimodoCard({ ...ready, state: 'not_enabled', enabled: false, mounted: null }, { prepare });
    const prepareButton = [...notEnabled.querySelectorAll('button')].find((b) => b.classList.contains('btn-primary'));
    prepareButton.click();
    expect(prepare).toHaveBeenCalledOnce();
    expect(notEnabled.textContent).toMatch(/Conecta|Connect/);
    expect([...kimodoCard(ready, { connected: true, prepare }).querySelectorAll('button')]).toHaveLength(0);
  });
});

describe('La guía de Kimodo en la documentación (REQ-132)', () => {
  const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
  it('está en README ES/EN y en docs/IA ES/EN @spec REQ-132', () => {
    for (const file of ['README.md', 'README.en.md']) {
      const text = readFileSync(path.join(root, file), 'utf8');
      expect(text, file).toContain(KIMODO_LINKS.llama);
      expect(text, file).toContain(KIMODO_LINKS.tokens);
      expect(text, file).toContain('PENDING');
      expect(text, file).toContain('Live Updates');
      expect(text, file).toContain('docs/screenshots/kimodo-animgen-menu-live-updates.png');
    }
    for (const file of ['docs/IA.md', 'docs/IA.en.md']) {
      const text = readFileSync(path.join(root, file), 'utf8');
      expect(text, file).toContain('unreal_generate_animation');
      expect(text, file).toContain('unreal_import_animation');
    }
  });
});
