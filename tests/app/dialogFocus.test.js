// =============================================================================
// DBV Unreal AI — Tests: foco del teclado en los diálogos (@spec REQ-145)
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { renderMarkdown } from '../../src/ai/markdown.js';
import { manageDialogFocus } from '../../src/app/dialogFocus.js';

const $ = (selector) => document.querySelector(selector);
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));
let stop;

beforeEach(() => {
  document.body.innerHTML = `
    <button id="opener">Abrir</button>
    <div id="overlay" class="modal-overlay hidden"><div class="modal-card">
      <button id="first">A</button><div class="hidden"><button id="unseen">B</button></div><button id="last">C</button>
    </div></div>`;
  stop = manageDialogFocus($('#overlay'));
});
afterEach(() => stop());

async function open() {
  $('#opener').focus();
  $('#overlay').classList.remove('hidden');
  await tick();
}

function tab(shiftKey = false) {
  const event = new KeyboardEvent('keydown', { key: 'Tab', shiftKey, bubbles: true, cancelable: true });
  document.activeElement.dispatchEvent(event);
  return event.defaultPrevented;
}

describe('foco en los diálogos', () => {
  it('al abrir, el foco entra en el diálogo; al cerrar, vuelve al botón que lo abrió', async () => {
    await open();
    expect($('.modal-card').contains(document.activeElement)).toBe(true);
    $('#first').focus();
    $('#overlay').classList.add('hidden');
    await tick();
    expect(document.activeElement).toBe($('#opener'));
  });

  it('si el diálogo ya ha puesto el foco en un botón suyo, no se lo quita', async () => {
    $('#opener').focus();
    $('#overlay').classList.remove('hidden');
    $('#last').focus();
    await tick();
    expect(document.activeElement).toBe($('#last'));
  });

  it('con Tab no se sale del diálogo, ni se llega a lo oculto', async () => {
    await open();
    $('#last').focus();
    expect(tab()).toBe(true);
    expect(document.activeElement).toBe($('#first'));
    expect(tab(true)).toBe(true);
    expect(document.activeElement).toBe($('#last'));
    $('#first').focus();
    expect(tab()).toBe(false);
  });
});

describe('encabezados de las respuestas', () => {
  it('no se salta niveles aunque la IA empiece por ###', () => {
    const levels = (text) => [...renderMarkdown(text).querySelectorAll('.md-heading')].map((node) => node.tagName);
    expect(levels('### Uno\n\ntexto\n\n#### Dos\n\n## Tres')).toEqual(['H3', 'H4', 'H3']);
    expect(levels('# Título\n\n### Apartado')).toEqual(['H2', 'H3']);
  });
});
