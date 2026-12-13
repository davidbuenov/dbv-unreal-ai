// =============================================================================
// DBV Unreal AI — Tests de escribir a la IA mientras trabaja
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { runAgent } from '../../src/ai/agentLoop.js';
import { createAiApp } from '../../src/ai/aiApp.js';
import { registerTranslations } from '../../src/ai/i18nBridge.js';
import { AI_TRANSLATIONS } from '../../src/ai/translations.js';

registerTranslations(AI_TRANSLATIONS);

const $ = (selector) => document.querySelector(`#panel ${selector}`);
const queued = () => [...document.querySelectorAll('#panel .ai-queue__text')].map((n) => n.textContent);
const users = () => [...document.querySelectorAll('#panel .ai-msg--user')].map((n) => n.textContent);
/** Escribe y pulsa «Enviar», como la persona. */
function type(text) {
  $('.ai-panel__input').value = text;
  $('.ai-panel__composer-actions .button--primary').click();
}

/** Una app con un agente cuyos turnos acaban cuando lo dice el test (o al cancelar). */
async function appWithAgent({ steering = false, steerOutcome = 'injected' } = {}) {
  document.body.innerHTML = '<div id="panel"></div><div id="connect"></div>';
  const prompts = [];
  const steers = [];
  const responses = [];
  const turns = [];
  let emit = null;
  const backend = {
    on: vi.fn(async (event, fn) => {
      if (event === 'acp-message') emit = fn;
      return () => {};
    }),
    aiProviders: vi.fn(async () => ({ ok: true, value: [] })),
    aiProjectStateLoad: vi.fn(async () => ({ ok: true, value: { version: 1, conversations: [{ id: 'c', title: 'C', createdAt: 1, entries: [] }], activeId: 'c', consents: ['acp:antigravity'] } })),
    aiProjectStateSave: vi.fn(async () => ({ ok: true })),
    aiListFiles: vi.fn(async () => ({ ok: true, value: [] })),
    acpStop: vi.fn(async () => ({ ok: true })),
    acpStart: vi.fn(async () => ({ ok: true })),
    acpSnapshot: vi.fn(async () => ({ ok: true, value: 0 })),
    acpChanges: vi.fn(async () => ({ ok: true, value: [] })),
    acpRespond: vi.fn(async (id, result) => responses.push(result)),
    acpNotify: vi.fn(async (method) => method === 'session/cancel' && turns.at(-1)('cancelled')),
    acpRequest: vi.fn(async (method, params) => {
      let value = {};
      if (method === 'initialize') value = steering ? { _meta: { steering: { supported: true } } } : {};
      if (method === 'session/new') value = { sessionId: 's' };
      if (method === '_session/steering') {
        steers.push(params);
        value = { outcome: steerOutcome };
      }
      if (method === 'session/prompt') {
        prompts.push(params.prompt[0].text);
        value = { stopReason: await new Promise((resolve) => turns.push(resolve)) };
      }
      return { ok: true, value };
    }),
  };
  const app = createAiApp({
    backend,
    host: {
      elements: { panel: document.getElementById('panel'), connectBody: document.getElementById('connect') },
      renderMarkdown: (el, text) => { el.textContent = text; },
      toast: vi.fn(), confirm: vi.fn(async () => 'send'), showPanel: vi.fn(), getFolderName: () => 'Demo', getActive: () => null,
    },
    initialFile: { showAi: true, active: 'a', connections: [{ id: 'a', name: 'Antigravity', provider: 'agent', baseUrl: 'acp:antigravity', model: 'antigravity' }] },
  });
  await app.onRootChanged('D:/Demo');
  return { app, prompts, steers, responses, emit: (m) => emit(m), end: (reason = 'end_turn') => turns.at(-1)(reason) };
}

/** Con un turno ya en marcha. */
async function working(options) {
  const ctx = await appWithAgent(options);
  ctx.done = ctx.app.ask('Construye la isla');
  await vi.waitFor(() => expect(ctx.prompts).toHaveLength(1));
  return ctx;
}

beforeEach(() => {
  Element.prototype.scrollIntoView = vi.fn();
});

describe('escribir a un agente mientras trabaja @spec REQ-146', () => {
  it('sin mensajes a mitad de turno (Antigravity): queda en cola y se envía al acabar, dentro de la misma espera', async () => {
    const ctx = await working();
    type('Se me olvidaba: de noche');
    type('y con niebla');
    await vi.waitFor(() => expect(queued()).toEqual(['Se me olvidaba: de noche', 'y con niebla']));
    expect($('.ai-panel__input').value).toBe('');
    expect(ctx.prompts).toHaveLength(1);
    ctx.end();
    await vi.waitFor(() => expect(ctx.prompts).toHaveLength(2));
    expect(ctx.prompts[1]).toContain('Se me olvidaba: de noche\n\ny con niebla');
    expect(queued()).toEqual([]);
    expect(ctx.app.isBusy()).toBe(true);
    ctx.end();
    await ctx.done;
    expect(ctx.app.isBusy()).toBe(false);
  });

  it('«Enviar ahora» interrumpe el turno y envía el mensaje; «×» lo quita', async () => {
    const ctx = await working();
    type('Esto no');
    type('Para, es en la otra isla');
    await vi.waitFor(() => expect(document.querySelectorAll('#panel .ai-queue__now')).toHaveLength(2));
    $('.ai-queue__item .ai-chip__remove').click();
    expect(queued()).toEqual(['Para, es en la otra isla']);
    $('.ai-queue__now').click();
    await vi.waitFor(() => expect(ctx.prompts).toHaveLength(2));
    expect(ctx.prompts[1]).toContain('Para, es en la otra isla');
    expect(ctx.prompts[1]).not.toContain('Esto no');
    ctx.end();
    await ctx.done;
  });

  it('«Detener» no envía la cola: el texto vuelve al cuadro', async () => {
    const ctx = await working();
    type('Otra cosa');
    await vi.waitFor(() => expect(document.querySelector('#panel .ai-queue__now')).not.toBeNull());
    [...document.querySelectorAll('#panel .ai-panel__composer-actions button')].find((b) => b.textContent === 'Stop').click();
    await ctx.done;
    expect(ctx.prompts).toHaveLength(1);
    expect($('.ai-panel__input').value).toBe('Otra cosa');
    expect(queued()).toEqual([]);
  });

  it('con una pregunta abierta, lo escrito es la respuesta: se cierra la pregunta y se envía', async () => {
    const ctx = await working();
    ctx.emit({ kind: 'request', id: 7, method: 'session/request_permission', params: { sessionId: 's', toolCall: { toolCallId: 'interaction_1', title: '¿Qué bioma?' }, options: [{ optionId: '1', kind: 'allow_once', name: 'Nieve' }, { optionId: '2', kind: 'allow_once', name: 'Selva' }] } });
    await vi.waitFor(() => expect($('.ai-permission')).not.toBeNull());
    type('Un desierto con oasis');
    await vi.waitFor(() => expect(ctx.prompts).toHaveLength(2));
    expect(ctx.responses).toEqual([{ outcome: { outcome: 'cancelled' } }]);
    expect(ctx.prompts[1]).toContain('My answer to your question "¿Qué bioma?": Un desierto con oasis');
    expect(users().at(-1)).toBe('Un desierto con oasis');
    ctx.end();
    await ctx.done;
  });

  it('con mensajes a mitad de turno (Claude Code, Codex) le llega ya, sin cortar ni abrir otro turno', async () => {
    const ctx = await working({ steering: true });
    type('Que sea de noche');
    await vi.waitFor(() => expect(users()).toEqual(['Construye la isla', 'Que sea de noche']));
    expect(ctx.steers).toHaveLength(1);
    expect(ctx.steers[0]).toMatchObject({ sessionId: 's', _meta: { steering: { idleBehavior: 'promptRequired' } } });
    expect(ctx.steers[0].prompt[0].text).toContain('Que sea de noche');
    expect(queued()).toEqual([]);
    ctx.end();
    await ctx.done;
    expect(ctx.prompts).toHaveLength(1);
  });

  it('si el agente no pudo recibirlo a mitad de turno, no se pierde: va en el siguiente', async () => {
    const ctx = await working({ steering: true, steerOutcome: 'promptRequired' });
    type('Que sea de noche');
    await vi.waitFor(() => expect(document.querySelector('#panel .ai-queue__now')).not.toBeNull());
    ctx.end();
    await vi.waitFor(() => expect(ctx.prompts).toHaveLength(2));
    ctx.end();
    await ctx.done;
    expect(users()).toEqual(['Construye la isla', 'Que sea de noche']);
  });
});

describe('escribir al asistente integrado mientras trabaja @spec REQ-146', () => {
  const tool = { name: 'look', description: '', parameters: {}, run: async () => 'ok' };
  const call = { text: '', toolCalls: [{ id: '1', name: 'look', arguments: '{}' }] };

  it('lo lee antes del siguiente paso, después de los resultados de las herramientas', async () => {
    const inbox = [[{ role: 'user', content: 'de noche' }]];
    const seen = [];
    const callModel = vi.fn(async ({ messages }) => {
      seen.push(messages.map((m) => m.role));
      return seen.length === 1 ? call : { text: 'hecho', toolCalls: [] };
    });
    const result = await runAgent({ callModel, tools: [tool], messages: [{ role: 'user', content: 'a' }], takeMessages: async () => inbox.shift() ?? [] });
    expect(seen).toEqual([['user'], ['user', 'assistant', 'tool', 'user']]);
    expect(result.outcome).toBe('done');
  });

  it('si llega mientras escribe la respuesta final, sigue en vez de acabar y con sus propios pasos', async () => {
    let calls = 0;
    const inbox = [[{ role: 'user', content: 'y otra cosa' }]];
    const callModel = vi.fn(async () => ({ text: `respuesta ${(calls += 1)}`, toolCalls: [] }));
    const result = await runAgent({ callModel, tools: [], messages: [{ role: 'user', content: 'a' }], maxSteps: 1, takeMessages: async () => inbox.shift() ?? [] });
    expect(result.messages.filter((m) => m.role === 'assistant').map((m) => m.content)).toEqual(['respuesta 1', 'respuesta 2']);
    expect(result.outcome).toBe('done');
  });
});
