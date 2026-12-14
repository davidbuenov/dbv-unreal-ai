// =============================================================================
// DBV Unreal AI — Tests del control de versiones: estado, guardar y recordatorio
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { APP_TRANSLATIONS } from '../../src/app/translations.js';
import { createVersioning, createVersionReminder, timeAgo, versioningLines, versioningSummary } from '../../src/unreal/versioning.js';

const ISLAND = 'E:/Islas/Mia/Mia.uefnproject';
const GAME = 'D:/Unreal/Demo/Demo.uproject';
const ok = (value) => ({ ok: true, value });
const gitState = (extra = {}) => ({ root: 'D:/Unreal', branch: 'main', lastCommit: 1000, changes: ['Demo/a.uasset'], bytes: 2 * 1024 * 1024, large: [], problem: null, detail: '', ...extra });
const status = (extra = {}) => ({ bProjectRevisionControlEnabled: true, activeProvider: 'Lore', userProvider: 'Lore', bConnected: true, bHasChangesToCheckIn: true, ...extra });

beforeAll(() => {
  window.DBV_I18N.register(APP_TRANSLATIONS);
  window.DBV_I18N.setLang('es');
});

beforeEach(() => localStorage.clear());

/** `live`: lo que contesta UEFN; `choice`: botón que se pulsa en cada confirmación. */
function setup({ disk, live = null, project = ISLAND, open = project, choice = () => 'save', toolResult = ok({ isError: false, text: '', value: null }), repair = ok({ repaired: true, pending: 26, backup: 'x' }) }) {
  const calls = [];
  const modal = { nodes: null, onClose: null };
  const api = {
    projectVersioning: vi.fn(async () => ok(disk)),
    loreRepair: vi.fn(async () => repair),
    projectCheckpoint: vi.fn(async (_project, files) => ok({ commit: 'abc1234', files: files.length })),
    uefnOverview: vi.fn(async () => ok({ projects: [{ path: open, open: true }] })),
    unrealCallTool: vi.fn(async (_endpoint, toolset, tool, args) => {
      calls.push([tool, args]);
      if (tool === 'GetRevisionControlStatus') return live ? ok({ isError: false, value: live }) : { ok: false, error: { message: 'no responde' } };
      return toolResult;
    }),
  };
  const toast = vi.fn();
  const confirm = vi.fn(async (options) => choice(options));
  const versioning = createVersioning({
    api,
    toast,
    confirm,
    getConnection: () => ({ status: 'online', uefn: project === ISLAND, projectPath: project.replace(/\//g, '\\'), endpoint: { port: 8000 } }),
    openModal: (nodes, { onClose }) => Object.assign(modal, { nodes: nodes.filter(Boolean), onClose }),
    closeModal: () => modal.onClose?.(),
  });
  return { api, calls, toast, confirm, versioning, modal };
}

const uefnDisk = (extra = {}) => ({ git: null, provider: null, known: true, uefn: true, ...extra });
const unrealDisk = (extra = {}) => ({ git: null, provider: null, known: true, uefn: false, ...extra });

describe('Control de versiones: qué se enseña', () => {
  it('distingue Git, Lore, ninguno y no se sabe', () => {
    expect(versioningSummary({ ...unrealDisk({ git: gitState() }), live: null })).toMatchObject({ kind: 'git', save: 'git' });
    expect(versioningSummary({ ...uefnDisk({ provider: 'Lore' }), live: null })).toMatchObject({ kind: 'editor', provider: 'Lore', save: null });
    expect(versioningSummary({ ...uefnDisk(), live: null })).toMatchObject({ kind: 'none', canEnableLore: false });
    expect(versioningSummary({ ...uefnDisk({ known: false }), live: null }).kind).toBe('unknown');
  });

  it('con una fusión a medias explica por qué no se puede guardar', () => {
    const state = { ...unrealDisk({ git: gitState({ problem: 'busy' }) }), live: null };
    expect(versioningSummary(state).save).toBeNull();
    expect(versioningLines(state).map((l) => l.text).join(' ')).toContain('fusión');
  });

  it('ningún estado enseña una clave sin traducir', () => {
    const states = [
      ...['noGit', 'busy', 'detached', 'noIdentity', 'error', null].map((problem) => unrealDisk({ git: gitState({ problem }) })),
      unrealDisk(), unrealDisk({ provider: 'Perforce', git: gitState() }), uefnDisk(), uefnDisk({ known: false }), uefnDisk({ provider: 'Lore' }),
    ];
    for (const state of states) for (const line of versioningLines({ ...state, live: null })) expect(line.text).not.toMatch(/vcs\.|\{/);
  });

  it('dice cuánto hace del último commit', () => {
    expect(timeAgo(0, 3 * 3600 * 1000)).toBe('hace 3 horas');
  });
});

describe('Guardar una versión', () => {
  it('en UEFN la guarda con Lore a través del editor, tras confirmarlo', async () => {
    const { versioning, calls, confirm } = setup({ disk: uefnDisk({ provider: 'Lore' }), live: status() });
    expect(await versioning.save(ISLAND)).toBe(true);
    expect(confirm.mock.calls[0][0].text).toContain('Se sube al servidor de Lore');
    expect(calls.map(([tool]) => tool)).toEqual(['GetRevisionControlStatus', 'CheckIn']);
  });

  it('no toca nada si se cancela o si UEFN tiene abierto otro proyecto', async () => {
    const cancelled = setup({ disk: uefnDisk({ provider: 'Lore' }), live: status(), choice: () => 'cancel' });
    expect(await cancelled.versioning.save(ISLAND)).toBe(false);
    const other = setup({ disk: uefnDisk({ provider: 'Lore' }), live: status(), open: 'E:/Islas/Otra/Otra.uefnproject' });
    expect(await other.versioning.save(ISLAND)).toBe(false);
    for (const { calls } of [cancelled, other]) expect(calls.map(([tool]) => tool)).not.toContain('CheckIn');
  });

  it('un error de la herramienta no cuenta como guardado', async () => {
    const { versioning, toast } = setup({ disk: uefnDisk({ provider: 'Lore' }), live: status(), toolResult: ok({ isError: true, text: 'sin conexión' }) });
    expect(await versioning.save(ISLAND)).toBe(false);
    expect(toast).toHaveBeenLastCalledWith('UEFN no pudo hacerlo: sin conexión', 'error');
  });

  it('si UEFN perdió la sesión de Epic, explica qué hacer', async () => {
    const text = 'Revision Control unavailable because user not logged in';
    const { versioning, confirm, toast } = setup({ disk: uefnDisk(), live: status({ activeProvider: 'None', userProvider: '' }), choice: ({ choices }) => choices.at(-1).key, toolResult: ok({ isError: true, text }) });
    expect(await versioning.enableLore(ISLAND)).toBe(false);
    const shown = confirm.mock.calls.at(-1)[0];
    expect(shown.title).toBe('UEFN ha perdido tu sesión de Epic');
    expect(shown.text).toContain('Cierra UEFN y vuelve a abrirlo');
    expect(shown.detail).toBe(text);
    expect(toast).not.toHaveBeenCalledWith(expect.anything(), 'error');
  });

  it('activa Lore y solo ofrece guardar si algo quedó pendiente', async () => {
    for (const pending of [false, true]) {
      const test = setup({ disk: uefnDisk(), live: status({ activeProvider: 'None', userProvider: '', bConnected: false }), choice: ({ choices }) => choices.at(-1).key });
      test.api.unrealCallTool.mockImplementation(async (_endpoint, _toolset, tool, args) => {
        test.calls.push([tool, args]);
        return ok({ isError: false, value: tool === 'GetRevisionControlStatus' ? status({ bHasChangesToCheckIn: pending }) : null });
      });
      expect(await test.versioning.enableLore(ISLAND)).toBe(true);
      expect(test.calls.map(([tool]) => tool)).toEqual(['SetProjectRevisionControlProvider', 'GetRevisionControlStatus', ...(pending ? ['CheckIn'] : [])]);
    }
  });

  it('sin conexión tras activar Lore, no lo da por guardado', async () => {
    const { versioning, toast } = setup({ disk: uefnDisk(), live: status({ activeProvider: 'None', userProvider: '', bConnected: false }), choice: ({ choices }) => choices.at(-1).key });
    expect(versioningSummary(await versioning.read(ISLAND)).canEnableLore).toBe(true);
    expect(await versioning.enableLore(ISLAND)).toBe(false);
    expect(toast).toHaveBeenLastCalledWith(expect.stringContaining('no está conectado'), 'error');
  });

  it('en Git enseña la lista y guarda justo esos ficheros', async () => {
    const { versioning, api, modal } = setup({ disk: unrealDisk({ git: gitState() }), project: GAME });
    const saving = versioning.save(GAME);
    await vi.waitFor(() => expect(modal.nodes).not.toBeNull());
    expect(modal.nodes.map((n) => n.textContent).join(' ')).toContain('Demo/a.uasset');
    modal.nodes.at(-1).querySelector('.btn-primary').click();
    expect(await saving).toBe(true);
    expect(api.projectCheckpoint).toHaveBeenCalledWith(GAME, ['Demo/a.uasset']);
  });

  it('en Git, cerrar la ventana no guarda nada', async () => {
    const { versioning, api, modal } = setup({ disk: unrealDisk({ git: gitState() }), project: GAME });
    const saving = versioning.save(GAME);
    await vi.waitFor(() => expect(modal.nodes).not.toBeNull());
    modal.onClose();
    expect(await saving).toBe(false);
    expect(api.projectCheckpoint).not.toHaveBeenCalled();
  });

  it('la tarjeta ofrece activar Lore en un proyecto de UEFN sin nada', async () => {
    const { versioning } = setup({ disk: uefnDisk(), live: status({ activeProvider: 'None', userProvider: 'None' }) });
    const card = versioning.card(ISLAND);
    await vi.waitFor(() => expect(card.textContent).toContain('Activar Lore'));
    expect(card.textContent).toContain('no tiene control de versiones');
  });
});

describe('Lore con la copia local dañada (REQ-148)', () => {
  const DAMAGE = `CheckIn failed: Address not found: ${'748358386cd5a2fa'.repeat(4)}-${'0'.repeat(32)}`;
  const last = ({ choices }) => choices.at(-1).key;

  it('la tarjeta ofrece repararlo, aunque Lore esté desconectado, y nada más', async () => {
    for (const provider of ['Lore', null]) {
      const { versioning } = setup({ disk: uefnDisk({ provider, loreDamaged: true }), live: status({ activeProvider: provider ?? 'None', userProvider: '' }) });
      const card = versioning.card(ISLAND);
      await vi.waitFor(() => expect(card.textContent).toContain('Reparar Lore'));
      expect(card.textContent).toContain('Los ficheros del proyecto están bien');
      expect(card.textContent).not.toMatch(/Guardar versión|Activar Lore/);
    }
  });

  it('si falla al guardar, explica los pasos en vez de enseñar solo el error', async () => {
    const { versioning, confirm, toast } = setup({ disk: uefnDisk({ provider: 'Lore' }), live: status(), choice: last, toolResult: ok({ isError: true, text: DAMAGE }) });
    expect(await versioning.save(ISLAND)).toBe(false);
    expect(confirm.mock.calls.at(-1)[0]).toMatchObject({ title: 'Lore no puede guardar versiones', detail: DAMAGE });
    expect(toast).not.toHaveBeenCalledWith(expect.anything(), 'error');
  });

  it('repara tras confirmarlo y dice qué hacer después', async () => {
    const { versioning, api, confirm } = setup({ disk: uefnDisk({ loreDamaged: true }), choice: last });
    expect(await versioning.repairLore(ISLAND)).toBe(true);
    expect(api.loreRepair).toHaveBeenCalledWith(ISLAND);
    expect(confirm.mock.calls.at(-1)[0].text).toContain('Pendientes de guardar como versión: 26');
    const cancelled = setup({ disk: uefnDisk({ loreDamaged: true }), choice: () => 'cancel' });
    expect(await cancelled.versioning.repairLore(ISLAND)).toBe(false);
    expect(cancelled.api.loreRepair).not.toHaveBeenCalled();
  });

  it('con UEFN abierto pide cerrarlo, y si falla dice que todo sigue como estaba', async () => {
    const titles = { conflict: 'Cierra UEFN antes de reparar', protocol: 'No se pudo reparar Lore' };
    for (const [kind, title] of Object.entries(titles)) {
      const { versioning, confirm } = setup({ disk: uefnDisk({ loreDamaged: true }), choice: last, repair: { ok: false, error: { kind, message: 'detalle' } } });
      expect(await versioning.repairLore(ISLAND)).toBe(false);
      expect(confirm.mock.calls.at(-1)[0].title).toBe(title);
    }
  });

  it('cada motivo de fallo se explica, y no dice «como estaba» si no se pudo restaurar', async () => {
    for (const message of ['noProgram', 'noLore', 'notPersonal', 'filesChanged', 'restoreFailed:C:/copias/x']) {
      const { versioning, confirm } = setup({ disk: uefnDisk({ loreDamaged: true }), choice: last, repair: { ok: false, error: { kind: 'protocol', message } } });
      await versioning.repairLore(ISLAND);
      const { text } = confirm.mock.calls.at(-1)[0];
      expect(text).not.toMatch(/vcs\.|\{/);
      expect(text.includes('Lore se ha dejado como estaba')).toBe(!message.startsWith('restoreFailed'));
      if (message.startsWith('restoreFailed')) expect(text).toContain('C:/copias/x');
    }
  });
});

describe('Recordatorio antes de que trabaje un agente', () => {
  const remind = (state, choice, saved = true) => {
    const versioning = { read: vi.fn(async () => state), save: vi.fn(async () => saved), enableLore: vi.fn(async () => saved) };
    const confirm = vi.fn(async () => choice);
    return { versioning, confirm, before: createVersionReminder({ versioning, confirm }) };
  };
  const pending = { ...unrealDisk({ git: gitState() }), live: null };

  it('avisa una sola vez por proyecto', async () => {
    const { before, confirm } = remind(pending, 'go');
    expect(await before(GAME)).toBe(true);
    expect(await before(GAME)).toBe(true);
    expect(confirm).toHaveBeenCalledTimes(1);
  });

  it('«Guardar y continuar» solo continúa si se guardó', async () => {
    expect(await remind(pending, 'act').before(GAME)).toBe(true);
    const failed = remind(pending, 'act', false);
    expect(await failed.before(GAME)).toBe(false);
    await failed.before(GAME);
    expect(failed.confirm).toHaveBeenCalledTimes(2);
  });

  it('cancelar para el turno y «No avisar más» se recuerda', async () => {
    expect(await remind(pending, 'cancel').before(GAME)).toBe(false);
    expect(await remind(pending, 'mute').before(GAME)).toBe(true);
    const later = remind(pending, 'cancel');
    expect(await later.before(GAME)).toBe(true);
    expect(later.confirm).not.toHaveBeenCalled();
  });

  it('con Lore dañado avisa, sin ofrecer un guardado que va a fallar', async () => {
    const { before, confirm } = remind({ ...uefnDisk({ provider: 'Lore', loreDamaged: true }), live: null }, 'cancel');
    expect(await before(ISLAND)).toBe(false);
    expect(confirm.mock.calls[0][0].title).toBe('Lore no puede guardar versiones');
    expect(confirm.mock.calls[0][0].choices.map((c) => c.key)).toEqual(['cancel', 'mute', 'go']);
  });

  it('calla si todo está guardado, no se sabe o no se puede leer', async () => {
    const quiet = [{ ...unrealDisk({ git: gitState({ changes: [] }) }), live: null }, { ...uefnDisk({ known: false }), live: null }, null];
    for (const state of quiet) {
      const { before, confirm } = remind(state, 'cancel');
      expect(await before(GAME)).toBe(true);
      expect(confirm).not.toHaveBeenCalled();
    }
  });
});
