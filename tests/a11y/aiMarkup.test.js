// =============================================================================
// DBV Unreal AI — Tests de accesibilidad de lo que pinta la IA
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-145

import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, it } from 'vitest';
import { renderMarkdown } from '../../src/ai/markdown.js';
import { applyChange, createProposal } from '../../src/ai/proposal.js';
import { createReviewCard } from '../../src/ai/reviewView.js';

it('los encabezados de una respuesta no se saltan niveles aunque empiece por ###', () => {
  const levels = (text) => [...renderMarkdown(text).querySelectorAll('.md-heading')].map((node) => node.tagName);
  expect(levels('### Uno\n\ntexto\n\n#### Dos\n\n## Tres')).toEqual(['H3', 'H4', 'H3']);
  expect(levels('# Título\n\n### Apartado')).toEqual(['H2', 'H3']);
});

it('en la revisión, marcar una casilla no cierra el fichero ni pierde el foco', async () => {
  const proposal = createProposal();
  await applyChange(proposal, { path: 'a.md', action: 'edit', search: 'uno', replace: 'dos' }, async () => 'uno\n');
  const card = createReviewCard({ proposal, check: async () => null, apply: async () => ({}), onDone() {}, openFile() {} });
  document.body.replaceChildren(card);
  expect(card.querySelector('summary input, summary button')).toBeNull();
  card.querySelector('details').open = true;
  const box = card.querySelector('.ai-file__accept');
  expect(box.getAttribute('aria-label')).toContain('a.md');
  box.focus();
  box.click();
  expect(card.querySelector('details').open).toBe(true);
  expect(document.activeElement).toBe(card.querySelector('.ai-file__accept'));
  expect(document.activeElement.checked).toBe(false);
});

it('ningún texto lleva un color fijo: en parte de los temas no se leería', () => {
  const sheets = readdirSync('src', { recursive: true }).filter((name) => name.endsWith('.css'));
  for (const name of sheets) {
    expect(readFileSync(join('src', name), 'utf8').match(/(?<![-\w])color:\s*(?:#|rgb|hsl)[^;]*/gi) ?? [], name).toEqual([]);
  }
});
