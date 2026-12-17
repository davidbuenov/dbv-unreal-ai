// =============================================================================
// DBV Unreal AI — Tests de lo que se ve mientras trabaja la IA
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createActivityLog } from '../../src/ai/activityLog.js';
import { agentFailure } from '../../src/ai/agentFailure.js';
import { createAiApp } from '../../src/ai/aiApp.js';
import { AI_TRANSLATIONS } from '../../src/ai/translations.js';
import { APP_TRANSLATIONS } from '../../src/app/translations.js';
import { describeActivity, followActivity, ownCall } from '../../src/unreal/activityLabels.js';
import { formatUsage } from '../../src/unreal/toolUsage.js';

beforeEach(() => {
  window.DBV_I18N.register(APP_TRANSLATIONS);
  window.DBV_I18N.register(AI_TRANSLATIONS);
  window.DBV_I18N.setLang('es');
  Element.prototype.scrollIntoView = vi.fn();
  document.body.innerHTML = '<div id="panel"></div><div id="connect"></div>';
});
afterEach(() => vi.useRealTimers());

const lines = () => [...document.querySelectorAll('.ai-act__summary')].map((n) => n.textContent);

describe('actividad agrupada @spec REQ-150', () => {
  const log = () => createActivityLog({ append: (node) => document.getElementById('panel').append(node) });
  const call = (id, tool, status, extra = {}) => ({ ...describeActivity({ tool: 'unreal_call_tool', action: tool, target: extra.target }), id, status, error: extra.error });

  it('una línea por acción, que se actualiza, con los fallos a la vista', () => {
    const activity = log();
    for (let i = 0; i < 13; i += 1) activity.update(call(`a${i}`, 'AddToSceneFromAsset', 'ok'));
    for (let i = 0; i < 6; i += 1) activity.update(call(`p${i}`, 'SetProperties', 'error', { target: 'Device_Sportbike', error: 'no existe' }));
    activity.update(call('p9', 'SetProperties', 'ok'));
    expect(document.querySelectorAll('.ai-act')[1].querySelector('li').className).toContain('error');
    activity.update(call('d', 'SetClassicDeviceOption', 'running', { target: 'Puerta' }));
    expect(lines()).toEqual(['✓Colocar objetos en el nivel · 13', '⚠Cambiar propiedades · 7 · fallaron 6 de 7', '●Configurar dispositivos · Puerta']);
    expect(document.querySelectorAll('.ai-act')[1].textContent).toContain('Device_Sportbike — no existe');
    activity.update({ id: 'd', status: 'ok' });
    expect(lines()[2]).toBe('✓Configurar dispositivos · Puerta');
    expect(activity.summary()).toEqual({ changes: [{ key: 'place', label: 'Colocar objetos en el nivel', count: 13 }, { key: 'properties', label: 'Cambiar propiedades', count: 1 }, { key: 'device', label: 'Configurar dispositivos', count: 1 }], errors: 6 });
  });

  it('tras un texto empieza otro bloque, y lo que acaba tarde se apunta en el suyo', () => {
    const activity = log();
    activity.mark();
    activity.update(call('1', 'SaveAsset', 'running'));
    document.getElementById('panel').append(document.createElement('p'));
    activity.mark();
    activity.update(call('2', 'SaveAsset', 'ok'));
    activity.update({ id: '1', status: 'ok' });
    expect([...document.getElementById('panel').children].map((n) => n.tagName)).toEqual(['DIV', 'P', 'DIV']);
    expect(lines()).toEqual(['✓Guardar', '✓Guardar']);
  });

  it('cuenta el tiempo de lo que tarda y deja de contar al acabar el turno', () => {
    vi.useFakeTimers();
    const activity = log();
    activity.update(call('1', 'BuildAll', 'running'));
    vi.advanceTimersByTime(8000);
    expect(lines()[0]).toBe('●Compilar · 8 s');
    activity.finish();
    expect(vi.getTimerCount()).toBe(0);
    expect(lines()[0]).toBe('·Compilar');
  });

  it('lo denegado se dice y no pasa a fallo; lo que no preguntó va en el detalle', () => {
    const activity = log();
    activity.update(call('1', 'SetProperties', 'denied'));
    activity.update({ id: '1', status: 'error' });
    activity.auto('look');
    activity.update(call('2', 'FindActors', 'ok'));
    expect(lines()).toEqual(['✗Cambiar propiedades · no se ha ejecutado', '✓Mirar el nivel']);
    expect(document.querySelectorAll('.ai-act__auto')[1].textContent).toContain('Sin pedirte permiso');
    expect(activity.summary()).toEqual({ changes: [], errors: 0 });
  });
});

describe('nombres de las acciones @spec REQ-150', () => {
  it('todas las familias están traducidas en los tres idiomas', async () => {
    const tools = ['verse_api_search', 'verse_reference', 'unreal_list_toolsets', 'FindActors', 'unreal_capture_viewport', 'ListDeviceAssets', 'find_assets', 'get_properties', 'ReadFile', 'list_graphs', 'GetLogEntries', 'project_memory_read', 'add_to_scene_from_class', 'DeleteActor', 'set_actor_transform', 'SetLabel', 'SetClassicDeviceOption', 'SetProperties', 'AddExpression', 'Replace', 'ImportFile', 'unreal_run_python', 'generate_world', 'project_task_update', 'SaveActor', 'BuildAll', 'generation_jobs', 'uefn_session_push', 'CheckIn', 'uefn_publish_check', 'uefn_publish_memory', 'uefn_publish_profile_start'];
    for (const lang of ['es', 'en', 'zh']) {
      window.DBV_I18N.setLang(lang);
      for (const tool of tools) expect(describeActivity({ tool }).label, `${lang} ${tool}`).not.toMatch(/^act\./);
      for (const acpKind of ['read', 'search', 'fetch', 'edit', 'delete', 'move', 'execute']) expect(describeActivity({ acpKind, title: 'x' }).label).not.toMatch(/^act\./);
    }
  });

  it('la revisión de publicación es una lectura propia @spec REQ-152', () => {
    window.DBV_I18N.setLang('es');
    expect(describeActivity({ tool: 'uefn_publish_check' })).toMatchObject({ key: 'publish', kind: 'read', label: 'Revisión de publicación' });
    expect(describeActivity({ tool: 'uefn_publish_memory' })).toMatchObject({ key: 'publish', kind: 'read' });
    expect(describeActivity({ tool: 'uefn_publish_profile' })).toMatchObject({ key: 'publish', kind: 'read' });
    expect(describeActivity({ tool: 'uefn_publish_images' })).toMatchObject({ key: 'publish', kind: 'read' });
    expect(describeActivity({ tool: 'uefn_publish_fit_image' })).toMatchObject({ key: 'publishImages', kind: 'modify', label: 'Imágenes de la ficha' });
    expect(describeActivity({ tool: 'uefn_publish_profile_stop' })).toMatchObject({ key: 'profiler', kind: 'other', label: 'Prueba de eficiencia' });
  });

  it('una herramienta desconocida se enseña con palabras, y una del agente con su título', () => {
    expect(describeActivity({ tool: 'unreal_call_tool', action: 'SetSplinePoint' })).toMatchObject({ label: 'Set spline point', kind: 'modify' });
    expect(describeActivity(ownCall({ title: 'Read mcp_schema.json', kind: 'read' }))).toMatchObject({ key: 'agentRead', target: 'Read mcp_schema.json' });
    expect(describeActivity(ownCall({ title: 'dbv-unreal-ai_verse_api_search', args: { query: 'ArcTan' } }))).toMatchObject({ key: 'verseApi', target: 'ArcTan' });
  });

  it('el pie dice qué cambió y qué falló; el tamaño queda en el detalle', () => {
    const usage = { calls: 20, text: 4096, images: 0, changes: [{ key: 'place', label: 'Colocar objetos en el nivel', count: 13 }], errors: 6 };
    expect(formatUsage(usage).text).toBe('Colocar objetos en el nivel: 13 · Fallos: 6');
    expect(formatUsage(usage).title).toContain('20 llamadas');
    expect(formatUsage({ ...usage, changes: [], errors: 0 }).text).toBe('Sin cambios en el proyecto');
  });

  it('sigue el registro sin repetir líneas y lee lo último al parar', async () => {
    vi.useFakeTimers();
    const all = [{ id: '1', at: 10, done: false }];
    const seen = [];
    const follow = followActivity({ since: 5, read: async (from) => ({ ok: true, value: all.filter((e) => e.at >= from) }), onEntry: (e) => seen.push(`${e.id}:${e.done}`) });
    await vi.advanceTimersByTimeAsync(2500);
    all.push({ id: '2', at: 10, done: false }, { id: '1', at: 12, done: true });
    await follow.stop();
    expect(seen).toEqual(['1:false', '2:false', '1:true']);
    expect(vi.getTimerCount()).toBe(0);
  });
});

describe('errores que el agente escribe como respuesta @spec REQ-149', () => {
  it('reconoce el error suelto y no una respuesta que hable de errores', () => {
    expect(agentFailure('Request contains an invalid argument.')).toBe('service');
    expect(agentFailure('Error: The stream was interrupted. Please continue the task.')).toBe('cut');
    expect(agentFailure('The model is overloaded.')).toBe('busy');
    for (const text of ['', 'He corregido el «Request contains an invalid argument».', `Internal error: ${'x'.repeat(400)}`]) expect(agentFailure(text)).toBeNull();
  });
});

/** Una app con Antigravity cuyo turno acaba cuando lo dice el test. */
async function appWithAgent() {
  const prompts = [];
  const turns = [];
  const responses = [];
  let emit = null;
  const backend = {
    on: async (event, fn) => {
      if (event === 'acp-message') emit = fn;
      return () => {};
    },
    aiProviders: async () => ({ ok: true, value: [] }),
    aiProjectStateLoad: async () => ({ ok: true, value: { version: 1, conversations: [{ id: 'c', title: 'C', createdAt: 1, entries: [] }], activeId: 'c', consents: ['acp:antigravity'] } }),
    aiProjectStateSave: async () => ({ ok: true }),
    aiListFiles: async () => ({ ok: true, value: [] }),
    acpStop: vi.fn(async () => ({ ok: true })),
    acpStart: async () => ({ ok: true }),
    acpSnapshot: async () => ({ ok: true, value: 0 }),
    acpChanges: async () => ({ ok: true, value: [] }),
    acpRespond: async (_id, result) => responses.push(result),
    acpNotify: vi.fn(async (method) => method === 'session/cancel' && turns.at(-1)('cancelled')),
    acpRequest: async (method, params) => {
      let value = {};
      if (method === 'session/new') value = { sessionId: 's' };
      if (method === 'session/prompt') {
        prompts.push(params.prompt[0].text);
        value = { stopReason: await new Promise((resolve) => turns.push(resolve)) };
      }
      return { ok: true, value };
    },
  };
  const app = createAiApp({
    backend,
    host: {
      elements: { panel: document.getElementById('panel'), connectBody: document.getElementById('connect') },
      renderMarkdown: (el, text) => { el.textContent = text; },
      toast: vi.fn(), confirm: async () => 'send', showPanel: vi.fn(), getFolderName: () => 'Demo', getActive: () => null,
      describeActivity: (call) => describeActivity(ownCall(call)),
    },
    initialFile: { showAi: true, active: 'a', connections: [{ id: 'a', name: 'Antigravity', provider: 'agent', baseUrl: 'acp:antigravity', model: 'antigravity' }] },
  });
  await app.onRootChanged('D:/Demo');
  const update = (body) => emit({ kind: 'notification', method: 'session/update', params: { sessionId: 's', update: body } });
  return {
    app, backend, prompts, responses,
    end: (reason = 'end_turn') => turns.at(-1)(reason),
    say: (text) => update({ sessionUpdate: 'agent_message_chunk', content: { type: 'text', text } }),
    tool: (id, title = 'view_file') => update({ sessionUpdate: 'tool_call', toolCallId: id, title, kind: 'read' }),
    ask: (id) => emit({ kind: 'request', id, method: 'session/request_permission', params: { sessionId: 's', toolCall: { toolCallId: 't', title: 'x' }, options: [{ optionId: 'yes', kind: 'allow_once', name: 'Sí' }] } }),
  };
}
const panelText = () => document.getElementById('panel').textContent;
const button = (text) => [...document.querySelectorAll('#panel button')].find((b) => b.textContent === text);

describe('¿está trabajando? @spec REQ-151', () => {
  const status = () => document.querySelector('#panel .ai-status');

  it('lo dice siempre: pensando, qué hace, cuánto lleva callada y a qué hora acabó', async () => {
    vi.useFakeTimers();
    const ctx = await appWithAgent();
    expect(status().className).toContain('hidden');
    const done = ctx.app.ask('Hola');
    await vi.waitFor(() => expect(ctx.prompts).toHaveLength(1));
    expect(status().textContent).toContain('La IA está trabajando');
    await vi.advanceTimersByTimeAsync(75_000);
    expect(status().textContent).toMatch(/Pensando · 1 min 1\d s · sin señales desde hace 1 min 1\d s/);
    ctx.tool('t1');
    expect(status().textContent).toContain('Leer ficheros: view_file');
    expect(status().textContent).not.toContain('sin señales');
    ctx.ask(5);
    await vi.advanceTimersByTimeAsync(10);
    expect(status().textContent).toContain('La IA espera tu respuesta');
    button('Detener').click();
    await done;
    expect(status().textContent).toContain('Detenida');
    expect(vi.getTimerCount()).toBeLessThanOrEqual(1);
  });

  it('si el turno acaba con un error del servicio no dice que ha terminado', async () => {
    vi.useFakeTimers();
    const ctx = await appWithAgent();
    for (const [text, expected] of [['Hecho', 'La IA ha terminado'], ['Request contains an invalid argument.', 'se ha parado por un error']]) {
      const before = ctx.prompts.length;
      const done = ctx.app.ask('x');
      await vi.waitFor(() => expect(ctx.prompts).toHaveLength(before + 1));
      ctx.say(text);
      ctx.end();
      await done;
      expect(status().textContent).toContain(expected);
    }
    await vi.advanceTimersByTimeAsync(5000);
    ctx.tool('t9');
    expect(status().textContent).toContain('La IA está trabajando');
  });
});

describe('el agente sigue trabajando con el turno cerrado @spec REQ-149', () => {
  /** Un turno que Antigravity cierra con el error de su servicio. */
  async function failedTurn() {
    vi.useFakeTimers();
    const ctx = await appWithAgent();
    const done = ctx.app.ask('Fase 3');
    await vi.waitFor(() => expect(ctx.prompts).toHaveLength(1));
    ctx.say('Request contains an invalid argument.');
    ctx.end();
    await done;
    return ctx;
  }

  it('explica el error y «Continuar» sigue con la tarea', async () => {
    const ctx = await failedTurn();
    expect(ctx.app.isBusy()).toBe(false);
    expect(panelText()).toContain('El servicio del agente rechazó una petición suya');
    button('Continuar').click();
    await vi.waitFor(() => expect(ctx.prompts).toHaveLength(2));
    expect(ctx.prompts[1]).toContain('Continúa donde lo dejaste');
    expect(button('Continuar')).toBeUndefined();
  });

  it('si sigue por su cuenta, vuelve a estar ocupada, enseña lo que hace y lo que se escriba espera a que acabe', async () => {
    const ctx = await failedTurn();
    await vi.advanceTimersByTimeAsync(12_000);
    ctx.tool('t1');
    expect(ctx.app.isBusy()).toBe(true);
    expect(panelText()).toContain('El agente sigue trabajando');
    expect(button('Continuar')).toBeUndefined();
    expect(lines()).toEqual(['●Leer ficheros · view_file']);
    document.querySelector('#panel .ai-panel__input').value = 'Y de noche';
    document.querySelector('#panel .ai-panel__composer-actions .button--primary').click();
    await vi.advanceTimersByTimeAsync(3 * 60_000);
    ctx.say('Ya está la fase 3');
    await vi.advanceTimersByTimeAsync(3 * 60_000);
    expect(ctx.prompts).toHaveLength(1);
    await vi.advanceTimersByTimeAsync(2 * 60_000);
    expect(panelText()).toContain('Ya está la fase 3');
    expect(ctx.prompts).toHaveLength(2);
    expect(ctx.prompts[1]).toContain('Y de noche');
  });

  it('se puede detener, y si no hace caso se cierra su proceso', async () => {
    const ctx = await failedTurn();
    ctx.tool('t1');
    await vi.advanceTimersByTimeAsync(100);
    button('Detener').click();
    await vi.advanceTimersByTimeAsync(100);
    expect(ctx.backend.acpNotify).toHaveBeenCalledWith('session/cancel', { sessionId: 's' });
    expect(ctx.app.isBusy()).toBe(false);
    ctx.backend.acpStop.mockClear();
    ctx.tool('t2');
    expect(ctx.backend.acpStop).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(5000);
    ctx.ask(9);
    await vi.advanceTimersByTimeAsync(100);
    expect(ctx.responses.at(-1)).toEqual({ outcome: { outcome: 'cancelled' } });
    expect(ctx.backend.acpStop).toHaveBeenCalledTimes(1);
    expect(panelText()).toContain('seguía trabajando después de detenerlo');
  });

  it('la cola de un turno que acaba bien no lo reabre', async () => {
    vi.useFakeTimers();
    const ctx = await appWithAgent();
    const done = ctx.app.ask('Hola');
    await vi.waitFor(() => expect(ctx.prompts).toHaveLength(1));
    ctx.say('Hecho');
    ctx.end();
    await done;
    ctx.say(' del todo');
    expect(ctx.app.isBusy()).toBe(false);
    expect(panelText()).not.toContain('sigue trabajando');
  });
});
