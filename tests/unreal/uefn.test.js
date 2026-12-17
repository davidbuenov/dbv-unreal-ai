// =============================================================================
// DBV Unreal AI — Tests: UEFN en la vista Proyecto
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================

import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it, vi } from 'vitest';
import { APP_TRANSLATIONS } from '../../src/app/translations.js';
import { canEnablePython, uefnKitCard, validKitName, createSessionTools, createVerseTools, skillAttribution, toolsForUefn, uefnDiagnosticCard, uefnPrompt, uefnRows, uefnSection, PUBLISH_RULES, VERSE_RULES, verseHeader } from '../../src/unreal/uefn.js';

beforeAll(() => {
  window.DBV_I18N.register(APP_TRANSLATIONS);
  window.DBV_I18N.setLang('es');
});

const project = (title, extra = {}) => ({ title, path: `D:/UEFN/${title}/${title}.uefnproject`, linked: false, compatibilityVersion: '43.10', open: false, newerThanInstalled: false, ...extra });
const overview = (projects) => ({ install: { root: 'C:/F', version: { version: '43.12', changelist: 1, source: 'build' } }, running: true, projects });

describe('UEFN en la vista Proyecto (REQ-122)', () => {
  it('pone primero el proyecto abierto y lleva la versión instalada', () => {
    // @spec REQ-122
    const { version, rows } = uefnRows(overview([project('Uno'), project('Abierto', { open: true })]));
    expect(version).toBe('43.12');
    expect(rows.map((r) => r.title)).toEqual(['Abierto', 'Uno']);
  });

  it('si no encuentra UEFN enseña los proyectos con un aviso, sin ofrecer abrirlo', () => {
    // @spec REQ-140
    const open = vi.fn();
    const nodes = uefnSection({ install: null, running: false, projects: [project('Uno')] }, { select: vi.fn(), open });
    const text = nodes.map((n) => n.textContent).join(' ');
    expect(text).toContain('Uno.uefnproject');
    expect(text).toContain('No encuentro UEFN');
    expect(text).not.toContain('Abrir UEFN');
  });

  it('sin encontrar UEFN ofrece elegir su carpeta; elegida a mano, la enseña y deja volver a la automática', () => {
    // @spec REQ-141
    const pickInstall = vi.fn();
    const clearInstall = vi.fn();
    const press = (nodes, text) => nodes.flatMap((n) => [...n.querySelectorAll('button')]).find((b) => b.textContent === text)?.click();
    press(uefnSection({ install: null, running: false, projects: [project('Uno')] }, { select: vi.fn(), pickInstall, clearInstall }), 'Elegir la carpeta de UEFN…');
    expect(pickInstall).toHaveBeenCalledOnce();
    const found = overview([project('Uno')]);
    const chosen = uefnSection({ ...found, install: { ...found.install, root: 'E:/Juegos/Fortnite', chosen: true } }, { select: vi.fn(), pickInstall, clearInstall });
    expect(chosen.map((n) => n.textContent).join(' ')).toContain('E:/Juegos/Fortnite');
    press(chosen, 'Volver a la detección automática');
    expect(clearInstall).toHaveBeenCalledOnce();
  });

  it('sin UEFN ni proyectos (o fuera de Windows) no muestra nada', () => {
    // @spec REQ-122
    expect(uefnSection({ install: null, running: false, projects: [] }, { select: vi.fn() })).toEqual([]);
    expect(uefnSection(null, { select: vi.fn() })).toEqual([]);
  });

  it('muestra el distintivo [UEFN] con la versión y avisa si el proyecto pide una UEFN más nueva', () => {
    // @spec REQ-122
    const select = vi.fn();
    const nodes = uefnSection(overview([project('Nuevo', { compatibilityVersion: '43.20', newerThanInstalled: true })]), { select });
    const text = nodes.map((n) => n.textContent).join(' ');
    expect(text).toContain('[UEFN] 43.12');
    expect(text).toContain('UEFN 43.20');
    expect(nodes[1].querySelector('.warning')).not.toBeNull();
    nodes[1].querySelector('button').click();
    expect(select).toHaveBeenCalledWith('D:/UEFN/Nuevo/Nuevo.uefnproject');
  });

  it('con UEFN cerrado ofrece «Abrir UEFN»; abierto en otro proyecto, cambiarlo desde UEFN', () => {
    // @spec REQ-122
    const open = vi.fn();
    const closed = uefnSection({ ...overview([project('Isla')]), running: false }, { select: vi.fn(), open });
    const button = [...closed[1].querySelectorAll('button')].find((b) => b.textContent === 'Abrir UEFN');
    button.click();
    expect(open).toHaveBeenCalledWith('Isla');
    const running = uefnSection(overview([project('Otra')]), { select: vi.fn(), open });
    expect(running[1].textContent).toContain('cámbialo desde UEFN');
    expect(running[1].textContent).not.toContain('Abrir UEFN');
  });

  it('con UEFN y sin proyectos lo dice', () => {
    // @spec REQ-122
    const nodes = uefnSection(overview([]), { select: vi.fn() });
    expect(nodes.map((n) => n.textContent).join(' ')).toContain('no se ha encontrado ningún proyecto');
  });
});

const diag = (overrides = {}) =>
  [
    { step: 1, key: 'uefn.diag.installed', ok: true, optional: false, detail: '43.12', fix: null },
    { step: 2, key: 'uefn.diag.editorOpen', ok: true, optional: false, detail: '', fix: null },
    { step: 3, key: 'uefn.diag.projectOpen', ok: true, optional: false, detail: 'DBVUnrealAITest', fix: null },
    { step: 4, key: 'uefn.diag.python', ok: false, optional: true, detail: '', fix: 'uefn.fix.enablePython' },
    { step: 5, key: 'uefn.diag.server', ok: true, optional: false, detail: '8000', fix: null },
    { step: 6, key: 'uefn.diag.toolsets', ok: true, optional: false, detail: '63', fix: null },
  ].map((row) => ({ ...row, ...(overrides[row.step] ?? {}) }));

describe('diagnóstico de UEFN (REQ-123)', () => {
  it('solo muestra filas de UEFN, sin las de Unreal Engine', () => {
    // @spec REQ-123
    const card = uefnDiagnosticCard({ title: 'MiIsla' }, diag(), { connect: vi.fn(), enablePython: vi.fn(), connected: false });
    const text = card.textContent;
    expect(card.querySelectorAll('li')).toHaveLength(6);
    expect(text).toContain('UEFN instalado (43.12)');
    expect(text).toContain('puerto 8000');
    for (const ue of ['PythonScriptPlugin', 'DBVUnrealAI', 'Fab', 'C++']) expect(text).not.toContain(ue);
  });

  it('Python es opcional: se marca con «–» y no impide conectar', () => {
    // @spec REQ-123
    const connect = vi.fn();
    const card = uefnDiagnosticCard({ title: 'P' }, diag(), { connect, enablePython: vi.fn(), connected: false });
    const marks = [...card.querySelectorAll('li > span')].map((s) => s.textContent);
    expect(marks).toEqual(['✓', '✓', '✓', '–', '✓', '✓']);
    const connectButton = [...card.querySelectorAll('button')].find((b) => b.textContent === 'Conectar con UEFN');
    expect(connectButton.className).toContain('btn-primary');
    connectButton.click();
    expect(connect).toHaveBeenCalled();
  });

  it('con el puerto ocupado explica cómo arreglarlo', () => {
    // @spec REQ-123
    const rows = diag({ 5: { ok: false, fix: 'uefn.fix.portBusy' }, 6: { ok: false, detail: '0', fix: 'uefn.fix.toolsets' } });
    const card = uefnDiagnosticCard({ title: 'P' }, rows, { connect: vi.fn(), enablePython: vi.fn(), connected: false });
    expect(card.textContent).toContain('Stop Server');
    expect(canEnablePython(rows)).toBe(false);
  });

  it('«Activar Python» solo aparece con el servidor de UEFN respondiendo y Python apagado', () => {
    // @spec REQ-123
    expect(canEnablePython(diag())).toBe(true);
    expect(canEnablePython(diag({ 4: { ok: true, fix: null } }))).toBe(false);
    const card = uefnDiagnosticCard({ title: 'P' }, diag({ 4: { ok: true, fix: null } }), { connect: vi.fn(), enablePython: vi.fn(), connected: true });
    expect(card.textContent).toContain('Conectado a UEFN');
    expect(card.textContent).not.toContain('Activar Python');
  });
});

describe('herramientas de la app con UEFN (REQ-123)', () => {
  const policy = { tools: ['unreal_call_tool', 'unreal_list_toolsets', 'library_list'], prefixes: ['generate_', 'verse_', 'project_memory_'] };
  const tool = (name) => ({ name });

  it('solo deja las que no necesitan nuestro plugin', () => {
    // @spec REQ-123
    const all = ['unreal_call_tool', 'unreal_run_python', 'unreal_dress_metahuman', 'library_send_to_unreal', 'generate_3d_model', 'level_zones_propose', 'verse_reference', 'project_memory_read', 'fab_install'].map(tool);
    expect(toolsForUefn(all, policy).map((t) => t.name)).toEqual(['unreal_call_tool', 'generate_3d_model', 'verse_reference', 'project_memory_read']);
  });

  it('sin la regla cargada no ofrece ninguna', () => {
    // @spec REQ-123
    expect(toolsForUefn([tool('unreal_call_tool')], null)).toEqual([]);
  });
});

describe('skill de Verse de Epic (REQ-124)', () => {
  const repository = 'https://github.com/magnusenebakk-epic/verse-skill';
  const base = { connect: vi.fn(), enablePython: vi.fn(), connected: true, installSkill: vi.fn(), updateSkill: vi.fn(), openUrl: vi.fn() };

  it('sin skill ofrece instalarla y dice de quién es', () => {
    // @spec REQ-124
    const card = uefnDiagnosticCard({ title: 'P' }, diag(), { ...base, skill: { installed: null, updateAvailable: false, repository } });
    const install = [...card.querySelectorAll('button')].find((b) => b.textContent === 'Instalar la skill de Verse de Epic');
    expect(install).toBeTruthy();
    install.click();
    expect(base.installSkill).toHaveBeenCalled();
    expect(card.textContent).toContain('Epic Games (Magnus Enebakk)');
  });

  it('instalada muestra commit y fecha, y «Actualizar» solo si hay commits nuevos', () => {
    // @spec REQ-124
    const installed = { commit: 'abc1234', date: '2026-10-14', path: 'x' };
    const card = uefnDiagnosticCard({ title: 'P' }, diag(), { ...base, skill: { installed, updateAvailable: false, repository } });
    expect(card.textContent).toContain('versión abc1234 del 2026-10-14');
    expect(card.textContent).not.toContain('Actualizar la skill');
    expect(card.textContent).not.toContain('Instalar la skill');
    const newer = uefnDiagnosticCard({ title: 'P' }, diag(), { ...base, skill: { installed, updateAvailable: true, repository } });
    expect(newer.textContent).toContain('Actualizar la skill de Verse');
  });

  it('el enlace abre el repositorio de Epic', () => {
    // @spec REQ-124
    const openUrl = vi.fn();
    const node = skillAttribution({ installed: null, repository }, openUrl);
    node.querySelector('a').click();
    expect(openUrl).toHaveBeenCalledWith(repository);
    expect(skillAttribution(null, openUrl)).toBeNull();
  });
});

describe('conocimiento de Verse para cualquier IA (REQ-125)', () => {
  it('el prompt lleva la regla de efectos, Scene Graph primero y BuildAll', () => {
    // @spec REQ-125
    const prompt = uefnPrompt({ projectName: 'DBVUnrealAITest', version: '43.12' });
    expect(VERSE_RULES).toHaveLength(11);
    // Lo nuevo de la 44.10 (REQ-160).
    expect(VERSE_RULES[10]).toMatch(/<predicts>.*Timeline.*Experimental APIs block publishing/s);
    expect(prompt).toContain('<transacts><no_rollback>');
    expect(prompt).toContain('class<final_super>(component)');
    expect(prompt).toContain('BuildAll');
    expect(prompt).toContain('verse_reference');
    expect(prompt).toContain('verse_api_search');
  });

  it('el prompt vale para la 43, la 44.00 y la 44.10, y solo cita toolsets que existen', () => {
    // @spec REQ-142
    const published = ['uefn-43.10', 'uefn-44.00', 'uefn-44.10'].map((version) => readFileSync(`tests/fixtures/unreal-mcp/${version}/list_toolsets.response.json`, 'utf8')).join('');
    const cited = uefnPrompt({}).match(/\b\w+\.\w+(?:Toolset|Subsystem)\b/g);
    expect(cited).toEqual(expect.arrayContaining(['SolarisEditor.VerseSourceEditorSubsystem', 'VerseToolset.VerseToolset', 'EntityEditor.SceneGraphEditorSubsystem', 'CreativeDeviceTools.CreativeDeviceSubsystem']));
    expect(cited.filter((name) => !published.includes(name))).toEqual([]);
  });

  it('no enseña creative_device como plantilla de jugabilidad ni habla de Python del motor', () => {
    // @spec REQ-125
    const prompt = uefnPrompt({});
    expect(prompt).toContain('Do NOT write gameplay in creative_device');
    expect(prompt).not.toMatch(/:= class\(creative_device\)/);
    expect(prompt).not.toContain('unreal_run_python');
    expect(prompt).not.toContain('OnBegin');
  });

  it('enseña a no referenciar actores con carga espacial desde una entidad', () => {
    // @spec REQ-125
    const prompt = uefnPrompt({ agent: true });
    expect(prompt).toContain('World references spatially loaded actor');
    expect(prompt).toContain('set bIsSpatiallyLoaded to false');
    expect(prompt).toContain('untick "Is Spatially Loaded"');
  });

  it('publicar: revisa antes de opinar, nunca dice «lista», sigue los 8 pasos y no guarda el código privado', () => {
    // @spec REQ-156, REQ-154
    const prompt = uefnPrompt({ agent: true });
    expect(prompt).toContain('before giving ANY opinion on whether the island is ready, call uefn_publish_check');
    expect(prompt).toContain('Never say the island is ready to publish');
    expect(prompt).toContain('never ask for it, store it or repeat it');
    expect(prompt).toContain('becomes permanent when the first release is approved');
    expect(prompt).toContain('You never enter the Creator Portal, answer IARC, accept terms or submit');
    expect(prompt).toContain('If the user asks you to publish, say plainly that you cannot publish');
    for (const step of ['1 review', '2 memory', '3 upload a private version', '4 Tools > Publishing Report', '5 Fortnite Developer Program', '6 Creator Portal', '7 release form', '8 submit for review']) expect(prompt).toContain(step);
  });

  it('ficha e imágenes: 4 etiquetas, sin inventar, generar solo si se acepta y potencia de 2 dentro del juego', () => {
    // @spec REQ-155, REQ-156, REQ-157
    const prompt = uefnPrompt({});
    expect(PUBLISH_RULES).toContain('dbv-unreal-ai/publish/ficha.md');
    expect(prompt).toContain('At most 4 tags');
    expect(prompt).toContain('cannot be changed again for 30 days');
    expect(prompt).toContain('Never invent features the island does not have');
    expect(prompt).toContain('OFFER it and generate only if the user accepts');
    expect(prompt).toContain('give a ready prompt for an external image generator');
    expect(prompt).toContain('a single focal point, strong contrast, readable when small');
    expect(prompt).toContain('never promise clicks');
    expect(prompt).toContain('Stretch To Power Of Two');
    expect(prompt).toContain('Island page images are NOT imported into the project');
    expect(prompt).toContain('the *.md files of dbv-unreal-ai/publish/');
  });

  it('la IA puede guardar una versión en Lore si se lo piden, y solo entonces', () => {
    // @spec REQ-147
    const prompt = uefnPrompt({ agent: true });
    expect(prompt).toContain('call CheckIn ONCE');
    expect(prompt).toContain('Never check in unless the user asked for it');
    expect(prompt).toContain('Never disconnect Lore');
    expect(prompt).not.toContain('Version control belongs to the user');
  });

  it('funciona aunque la skill no esté instalada: las reglas van en el prompt', () => {
    // @spec REQ-125
    expect(uefnPrompt({}).split('\n').filter((line) => /^\d+\. /.test(line))).toHaveLength(VERSE_RULES.length);
  });

  it('las herramientas de Verse llaman a Rust y devuelven su texto', async () => {
    // @spec REQ-125
    const run = vi.fn(async () => ({ ok: true, value: 'Topics of Epic' }));
    const [reference] = createVerseTools({ specs: [{ name: 'verse_reference', description: 'd', inputSchema: { type: 'object', properties: { topic: { type: 'string' } }, required: [] } }], run });
    expect(reference.label({ topic: 'gotchas' })).toBe('Verse: reference · gotchas');
    expect(await reference.run({ topic: 'gotchas' })).toBe('Topics of Epic');
    expect(run).toHaveBeenCalledWith('verse_reference', { topic: 'gotchas' });
  });
});

describe('escribir Verse (REQ-127)', () => {
  it('todo .verse nuevo lleva la cabecera DBV de 6 líneas con #', () => {
    // @spec REQ-127, REQ-69
    const lines = verseHeader('DBVUnrealAITest').split('\n').slice(1);
    expect(lines).toHaveLength(6);
    expect(lines.every((line) => line.startsWith('# '))).toBe(true);
    expect(lines[1]).toContain('DBVUnrealAITest');
    expect(uefnPrompt({ projectName: 'DBVUnrealAITest' })).toContain('# Generated with DBV Unreal AI');
  });

  it('el prompt limita los cambios a Verse de Content/ y nombra zz_ lo de prueba', () => {
    // @spec REQ-127
    const prompt = uefnPrompt({});
    expect(prompt).toContain('Verse files under Content/');
    expect(prompt).toContain('zz_');
  });
});

describe('sesión de UEFN (REQ-128)', () => {
  const spec = (name) => ({ name, description: 'd', inputSchema: { type: 'object', properties: {}, required: [] } });
  const specs = ['uefn_session_start', 'uefn_session_push', 'uefn_session_status', 'uefn_verse_output'].map(spec);

  it('arrancar pide aprobación y avisa de que guarda el nivel y tarda unos 2 minutos', async () => {
    // @spec REQ-128
    const askApproval = vi.fn(async () => 'once');
    const run = vi.fn(async () => ({ ok: true, value: 'Session: Completed' }));
    const [start] = createSessionTools({ specs, run, askApproval });
    expect(start.parameters.properties.purpose).toBeTruthy();
    expect(await start.run({ purpose: 'Probar la zona' })).toBe('Session: Completed');
    const request = askApproval.mock.calls[0][0];
    expect(request.purpose).toContain('2 minutos');
    expect(request.purpose).toContain('Probar la zona');
    expect(run).toHaveBeenCalledWith('uefn_session_start', {});
  });

  it('si se deniega no se ejecuta', async () => {
    // @spec REQ-128
    const run = vi.fn();
    const [, push] = createSessionTools({ specs, run, askApproval: async () => 'deny' });
    expect(await push.run({ wait_for: 'ZZTEST' })).toContain('DENIED');
    expect(run).not.toHaveBeenCalled();
  });

  it('la prueba guiada del profiler pide permiso y las lecturas de publicación no', async () => {
    // @spec REQ-153
    const publish = ['uefn_publish_check', 'uefn_publish_profile', 'uefn_publish_profile_start'].map(spec);
    const askApproval = vi.fn(async () => 'once');
    const onAction = vi.fn();
    const run = vi.fn(async () => ({ ok: true, value: 'ok' }));
    const [check, profile, start] = createSessionTools({ specs: publish, readOnly: new Set(['uefn_publish_check', 'uefn_publish_profile']), toolset: 'UEFN publishing', run, askApproval, onAction });
    await check.run({});
    await profile.run({});
    expect(askApproval).not.toHaveBeenCalled();
    await start.run({ purpose: 'Medir la isla' });
    expect(askApproval).toHaveBeenCalledWith(expect.objectContaining({ toolset: 'UEFN publishing', tool: 'uefn_publish_profile_start' }));
    expect(onAction).toHaveBeenLastCalledWith(expect.objectContaining({ toolset: 'UEFN publishing', kind: 'modify' }));
  });

  it('leer el estado y la salida de Verse no pide permiso', async () => {
    // @spec REQ-128
    const askApproval = vi.fn();
    const run = vi.fn(async () => ({ ok: true, value: 'zz_test.verse:8 ZZTEST hola' }));
    const tools = createSessionTools({ specs, run, askApproval });
    expect(await tools[3].run({ pattern: 'ZZTEST' })).toContain('ZZTEST hola');
    await tools[2].run({});
    expect(askApproval).not.toHaveBeenCalled();
    expect(tools[3].parameters.properties.purpose).toBeUndefined();
  });
});

describe('UEFNKit integrado (REQ-131)', () => {
  const kit = { version: '2.4.0', commit: '431cf6c', repository: 'https://github.com/magnusenebakk-epic/UEFNKit' };
  const actions = () => ({ duplicate: vi.fn(), install: vi.fn(), exportZip: vi.fn(), remove: vi.fn(), openUrl: vi.fn() });

  it('ofrece copia de pruebas, ejemplo de Epic, exportar y eliminar, y dice que es de Epic', () => {
    // @spec REQ-131
    const a = actions();
    const card = uefnKitCard({ title: 'DBVFornite', open: false }, kit, a);
    const labels = [...card.querySelectorAll('button')].map((b) => b.textContent);
    expect(labels).toEqual(['Hacer una copia de pruebas', 'Instalar un ejemplo de Epic', 'Exportar para compartir', 'Eliminar proyecto']);
    expect(card.textContent).toContain('UEFNKit 2.4.0 de Epic Games (Magnus Enebakk)');
    expect(card.textContent).toContain('431cf6c');
    card.querySelector('a').click();
    expect(a.openUrl).toHaveBeenCalledWith(kit.repository);
    expect(card.querySelector('.btn-danger').textContent).toBe('Eliminar proyecto');
  });

  it('con el proyecto abierto en UEFN explica qué se puede hacer y no deja eliminarlo', () => {
    // @spec REQ-131
    const card = uefnKitCard({ title: 'P', open: true }, kit, actions());
    expect(card.textContent).toContain('no aparecerán en la lista de proyectos de UEFN hasta que la actualices');
    expect(card.textContent).toContain('para eliminarlo tienes que cerrarlo en UEFN');
    const remove = card.querySelector('.btn-danger');
    expect(remove.disabled).toBe(true);
    expect(remove.title).toBe('Cierra el proyecto en UEFN para poder eliminarlo.');
    expect(uefnKitCard({ title: 'P', open: false }, kit, actions()).querySelector('.btn-danger').disabled).toBe(false);
  });

  it('los nombres siguen la regla de UEFNKit', () => {
    // @spec REQ-131
    expect(validKitName('DBVFornite_Test')).toBe(true);
    expect(validKitName('1Copia')).toBe(false);
    expect(validKitName('con espacio')).toBe(false);
    expect(validKitName('')).toBe(false);
  });
});
