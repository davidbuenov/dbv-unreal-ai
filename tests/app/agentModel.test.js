// =============================================================================
// DBV Unreal AI — Tests del modelo que usa de verdad un agente
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// Regresión (2026-12-13, la vio el usuario): la conexión guardaba `gemini-3.8-flash`, que Antigravity ya no ofrece.
// Ajustes enseñaba «Gemini 4 Neon» como elegido sin estarlo, y la conversación, el modelo retirado.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { agentModelLabel, findAgentModel, isModelRefused, rememberAcceptedModels, sessionModel } from '../../src/ai/agentModels.js';
import { createAiApp } from '../../src/ai/aiApp.js';
import { createConnectWizard } from '../../src/ai/connectWizard.js';
import { registerTranslations } from '../../src/ai/i18nBridge.js';
import { AI_TRANSLATIONS } from '../../src/ai/translations.js';

registerTranslations(AI_TRANSLATIONS);
window.DBV_I18N.setLang('es');

// Lo que anuncia `agy_acp_server` (2026-12-13).
const OPTIONS = (current = 'gemini-4-neon') => [
  { id: 'model', category: 'model', currentValue: current, options: [{ value: 'gemini-4-neon', name: 'Gemini 4 Neon' }, { value: 'gemini-4-carbon', name: 'Gemini 4 Carbon' }] },
  { id: 'thinking_level', category: 'thought_level', currentValue: 'high', options: [{ value: 'high', name: 'High' }] },
];
const agent = (model) => ({ id: 'a', name: 'Antigravity', provider: 'agent', baseUrl: 'acp:antigravity', model, reasoningEffort: 'high' });

beforeEach(() => {
  localStorage.clear();
  Element.prototype.scrollIntoView = vi.fn();
});

describe('nombres y listas de modelos @spec REQ-67', () => {
  it('saca un nombre legible del id', () => {
    expect(['gemini-4-neon', 'gemini-3.8-flash', 'claude-opus-5-5', 'claude-haiku-4-5-20251001', 'gpt-6-luna', 'gpt-5.6-terra', 'qwen3:8b'].map(agentModelLabel)).toEqual(['Gemini 4 Neon', 'Gemini 3.8 Flash', 'Claude Opus 5.5', 'Claude Haiku 4.5 20251001', 'GPT-6-Luna', 'GPT-5.6-Terra', 'qwen3:8b']);
  });

  it('reconoce el esfuerzo al final del id sin confundir dos modelos que empiezan igual', () => {
    const models = [{ id: 'gemini-pro-orchestrator' }, { id: 'gemini-pro-orchestrator-neon' }];
    expect(findAgentModel(models, 'gemini-pro-orchestrator-neon').id).toBe('gemini-pro-orchestrator-neon');
    expect(findAgentModel(models, 'gemini-pro-orchestrator-high').id).toBe('gemini-pro-orchestrator');
    expect(findAgentModel(models, 'gemini-pro-orchestrator-argon')).toBeNull();
  });

  it('solo da por rechazado un modelo si el agente anunció los suyos con los mismos ids', () => {
    expect(isModelRefused('antigravity', 'claude-opus-5-5')).toBe(false);
    rememberAcceptedModels('antigravity', sessionModel(OPTIONS()).accepted);
    rememberAcceptedModels('claude', ['opus', 'sonnet']);
    expect(isModelRefused('antigravity', 'claude-opus-5-5')).toBe(true);
    expect(isModelRefused('antigravity', 'gemini-4-carbon-low')).toBe(false);
    expect(isModelRefused('claude', 'claude-opus-5-5')).toBe(false);
  });
});

describe('la conversación dice el modelo que se usa @spec REQ-67', () => {
  async function ask(model) {
    document.body.innerHTML = '<div id="panel"></div><div id="connect"></div>';
    const backend = {
      on: vi.fn(async () => () => {}),
      aiProviders: vi.fn(async () => ({ ok: true, value: [] })),
      aiProjectStateLoad: vi.fn(async () => ({ ok: true, value: { version: 1, conversations: [{ id: 'c', title: 'C', createdAt: 1, entries: [] }], activeId: 'c', consents: ['acp:antigravity'] } })),
      aiProjectStateSave: vi.fn(async () => ({ ok: true })),
      aiListFiles: vi.fn(async () => ({ ok: true, value: [] })),
      acpStop: vi.fn(async () => ({ ok: true })),
      acpStart: vi.fn(async () => ({ ok: true })),
      acpSnapshot: vi.fn(async () => ({ ok: true, value: 0 })),
      acpChanges: vi.fn(async () => ({ ok: true, value: [] })),
      acpRequest: vi.fn(async (method, params) => {
        if (method === 'session/new') return { ok: true, value: { sessionId: 's', configOptions: OPTIONS() } };
        if (method === 'session/set_config_option' && params.configId === 'model') {
          const known = OPTIONS()[0].options.some((o) => o.value === params.value);
          return known ? { ok: true, value: { configOptions: OPTIONS(params.value) } } : { ok: false, error: { kind: 'badRequest', message: 'not available' } };
        }
        return { ok: true, value: method === 'session/prompt' ? { stopReason: 'end_turn' } : {} };
      }),
    };
    const app = createAiApp({
      backend,
      host: {
        elements: { panel: document.getElementById('panel'), connectBody: document.getElementById('connect') },
        renderMarkdown: (el, text) => { el.textContent = text; },
        toast: vi.fn(), confirm: vi.fn(async () => 'send'), showPanel: vi.fn(), getFolderName: () => 'Demo', getActive: () => null,
      },
      initialFile: { showAi: true, active: 'a', connections: [agent(model)] },
    });
    await app.onRootChanged('D:/Demo');
    const header = () => [...document.querySelectorAll('#panel option')].map((o) => o.textContent).find((text) => text.startsWith('Antigravity'));
    const before = header();
    await app.ask('Hola');
    return { before, after: header(), notes: [...document.querySelectorAll('#panel .ai-note')].map((n) => n.textContent).join('\n'), backend };
  }

  it('si el agente rechaza el modelo guardado, avisa y enseña el que está usando', async () => {
    const { before, after, notes } = await ask('gemini-3.8-flash');
    expect(before).toBe('Antigravity · Gemini 3.8 Flash');
    expect(after).toBe('Antigravity · Gemini 4 Neon (High)');
    expect(notes).toContain('no acepta el modelo elegido, Gemini 3.8 Flash. Está usando Gemini 4 Neon (High)');
  });

  it('si lo acepta, enseña el elegido y no avisa', async () => {
    const { after, notes } = await ask('gemini-4-carbon');
    expect(after).toBe('Antigravity · Gemini 4 Carbon');
    expect(notes).not.toContain('no acepta');
  });

  it('sin modelo elegido no pide ninguno y enseña el que usa el agente', async () => {
    const { before, after, notes, backend } = await ask('antigravity');
    expect(before).toBe('Antigravity');
    expect(after).toBe('Antigravity · Gemini 4 Neon (High)');
    expect(notes).not.toContain('no acepta');
    expect(backend.acpRequest.mock.calls.some(([method, params]) => method === 'session/set_config_option' && params.configId === 'model')).toBe(false);
  });
});

describe('Ajustes no enseña un modelo que no está guardado @spec REQ-67', () => {
  async function settings(model, list) {
    document.body.innerHTML = '<div id="host"></div>';
    const host = document.getElementById('host');
    const backend = {
      aiDetect: async () => ({ ok: true, value: { servers: [], tools: [{ name: 'agy_acp_server', path: 'C:/a.exe' }, { name: 'node', path: 'C:/n.exe' }] } }),
      aiProviders: async () => ({ ok: true, value: [] }),
      aiConnections: async () => ({ ok: true, value: { connections: [agent(model)], active: 'a', showAi: true } }),
      aiListAgentModels: vi.fn(async () => ({ ok: true, value: list })),
      aiSetPreferences: vi.fn(),
      openExternalUrl: vi.fn(),
    };
    await createConnectWizard({ host, backend, onChanged: vi.fn(), onAgent: vi.fn(), notify: vi.fn() }).open();
    await vi.waitFor(() => expect(host.querySelector('.ai-agent-gear')).toBeTruthy());
    host.querySelector('.ai-agent-gear').click();
    await vi.waitFor(() => expect(host.querySelector('.ai-agent-settings select option')?.textContent).not.toBe('…'));
    const select = host.querySelector('.ai-agent-settings select');
    return { summary: host.querySelector('[data-agent-summary="antigravity"]').textContent, select, options: [...select.options] };
  }
  const LIST = [{ id: 'gemini-4-neon', label: 'Gemini 4 Neon' }, { id: 'claude-opus-5-5', label: 'Claude Opus 5.5' }];

  it('un modelo retirado sale como «ya no está disponible», no como el primero de la lista', async () => {
    const { summary, select } = await settings('gemini-3.8-flash', LIST);
    expect(summary).toBe('Gemini 3.8 Flash (ya no está disponible)');
    expect(select.selectedOptions[0].textContent).toBe('Gemini 3.8 Flash (ya no está disponible)');
    expect(select.value).toBe('gemini-3.8-flash');
  });

  it('los que el agente rechaza no se pueden elegir', async () => {
    rememberAcceptedModels('antigravity', ['gemini-4-neon']);
    const { options } = await settings('gemini-4-neon', LIST);
    expect(options.map((o) => [o.textContent, o.disabled])).toEqual([['Gemini 4 Neon', false], ['Claude Opus 5.5 (este agente no lo acepta)', true]]);
  });

  it('si la CLI no da su lista, no dice que el modelo guardado haya desaparecido', async () => {
    const { summary, select } = await settings('gemini-4-neon', []);
    expect(summary).toBe('Gemini 4 Neon High');
    expect(select.selectedOptions[0].textContent).toBe('Gemini 4 Neon');
  });
});
