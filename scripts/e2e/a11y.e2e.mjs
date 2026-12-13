// =============================================================================
// DBV Unreal AI — Banco de accesibilidad
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// axe-core (WCAG 2.2 AA) en cada vista y diálogo con los 10 temas, el foco de los diálogos con pulsaciones reales y
// la barra superior con la ventana estrecha (lo que pasa al ampliar con Ctrl y +). Adaptado del de dbv-tauri-starter.
// axe solo detecta una parte de los fallos: un lector de pantalla se prueba a mano. Añade aquí cada pantalla nueva.
//
// @spec REQ-145, REQ-146

import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { findEdge, launch } from './harness.mjs';
import { connection, customInvoke, extra } from './mock.mjs';

if (!findEdge()) {
  console.log('Sin Edge/Chromium: se omite este banco (define EDGE_PATH para indicarlo).');
  process.exit(0);
}

const AXE = readFileSync(createRequire(import.meta.url).resolve('axe-core/axe.min.js'), 'utf8');
const TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa', 'best-practice'];
const appDir = path.join(path.dirname(path.dirname(path.dirname(fileURLToPath(import.meta.url)))), 'src').replace(/\\/g, '/');
const shots = process.env.E2E_SCREENSHOT_DIR;

let failed = 0;
const ok = (name, cond, detail = '') => {
  console.log(`${cond ? '  ok ' : '  FALLA'} ${name}${cond || !detail ? '' : '\n        ' + detail}`);
  if (!cond) failed++;
};

// Un proyecto abierto en UEFN, para ver sus detalles en la vista Proyecto.
const ISLAND = { title: 'Isla', path: 'D:/UEFN/Isla/Isla.uefnproject', dir: 'D:/UEFN/Isla', linked: false, compatibilityVersion: '44.00', open: true, newerThanInstalled: false };
const uefn = {
  uefn_overview: { install: { root: 'C:/Fortnite', version: { version: '44.00' } }, running: true, projects: [ISLAND, { ...ISLAND, title: 'Otra', path: 'D:/UEFN/Otra/Otra.uefnproject', dir: 'D:/UEFN/Otra', open: false }] },
  uefn_diagnostics: [],
  uefn_skill_status: { installed: null, updateAvailable: false, repository: 'https://github.com/x/verse-skill' },
  uefn_kit_info: { version: '2.4.0', commit: '431cf6c', repository: 'https://github.com/x/UEFNKit' },
  unreal_recent_projects: ['D:/P/Uno/Uno.uproject', 'D:/P/Dos/Dos.uproject'],
};
const replies = JSON.stringify({ ...JSON.parse(extra([connection], true)), ...uefn });

const view = (id) => `document.querySelector('.nav-item[data-view="${id}"]').click(); await wait(700);`;
const type = (text) => `{ const i = document.querySelector('.ai-panel__input'); i.value = ${JSON.stringify(text)}; document.querySelector('.ai-panel__composer-actions .button--primary').click(); }`;
/** Cada pantalla: cómo se abre, cómo se cierra y qué tiene que verse. */
const SCREENS = [
  ...['project', 'plan', 'generate', 'fab', 'library', 'settings'].map((id) => ({ name: `vista ${id}`, open: view(id) })),
  { name: 'proyecto UEFN seleccionado', open: `${view('project')} document.querySelector('.editor-card[data-path="${ISLAND.path}"] button').click(); await wait(600); document.querySelector('.kit-card summary').click();`, expect: `document.querySelector('.editor-card--selected + .project-details .kit-card[open]')` },
  // El modelo simulado pide Python: queda la tarjeta de aprobación abierta y, con el turno en marcha, un mensaje en cola.
  { name: 'conversación con una aprobación y un mensaje en cola', open: `${view('chat')} await wait(900); if (!document.querySelector('.ai-queue__item')) { ${type('Calcula')} await wait(1200); ${type('Y en rojo')} await wait(300); }`, expect: `document.querySelector('.unreal-approval') && document.querySelector('.ai-queue__item')` },
  { name: '«Temas y colores»', open: `document.getElementById('btn-themes').click()`, close: `document.querySelector('.dbv-theme__close').click()`, expect: `document.querySelector('.dbv-theme__dialog')` },
  { name: 'guía de conexión', open: `(await import('./ai/guide.js')).openGuide()`, close: `document.querySelector('.ai-guide__close').click()`, expect: `document.querySelector('.ai-guide')` },
];

const run = (h, body) => h.eval(`const wait = (ms) => new Promise((r) => setTimeout(r, ms)); ${body}`);
const audit = (h) => run(h, `const r = await axe.run(document, { runOnly: { type: 'tag', values: ${JSON.stringify(TAGS)} }, rules: { 'target-size': { enabled: true } } });
  return r.violations.flatMap((v) => v.nodes.map((n) => v.id + ' · ' + n.target.join(' ') + ' · ' + (n.any[0]?.message ?? n.all[0]?.message ?? n.none[0]?.message ?? v.help)))`);

const h = await launch({ appDir, docPath: 'C:/x.md', docContent: '', extraInvoke: replies, customInvoke, width: 1280, height: 820 });
try {
  await h.sleep(1200);
  await h.eval(`${AXE}\n;window.axe = window.axe || axe; document.documentElement.style.setProperty('--transition', '0ms')`);
  const themes = await h.eval(`return DBVThemes.CURATED_THEMES.map((t) => t.id)`);
  for (const [index, screen] of SCREENS.entries()) {
    await run(h, screen.open);
    await h.sleep(300);
    if (screen.expect) ok(`${screen.name}: se abre con su contenido`, await h.eval(`return Boolean(${screen.expect})`));
    const found = new Map();
    for (const theme of themes) {
      await h.eval(`DBVThemes.setTheme(${JSON.stringify(theme)})`);
      await h.sleep(150);
      for (const item of await audit(h)) found.set(item, [...(found.get(item) ?? []), theme]);
      if (shots && theme === 'sepia') await h.screenshot(path.join(shots, `a11y-${index}.png`));
    }
    ok(`${screen.name}: axe sin fallos en los ${themes.length} temas`, found.size === 0, [...found].map(([item, ids]) => `${item} [${ids.join(', ')}]`).join('\n        '));
    if (screen.close) await run(h, screen.close);
    await h.sleep(200);
  }

  // ── Foco con el teclado de verdad ───────────────────────────────────────────────────────────────
  await run(h, view('project'));
  await h.eval(`document.querySelector('.nav-item[data-view="project"]').focus()`);
  await h.key('F1', 'F1', 112);
  await h.sleep(500);
  const inside = [];
  for (let i = 0; i < 30; i++) {
    inside.push(await h.eval(`return document.querySelector('#help-modal .modal-card').contains(document.activeElement)`));
    await h.key('Tab', 'Tab', 9, i % 8 === 7 ? 8 : 0);
  }
  await h.key('Escape', 'Escape', 27);
  await h.sleep(300);
  const back = await h.eval(`return document.activeElement?.dataset?.view ?? document.activeElement?.tagName`);
  ok('ayuda (F1): el foco entra, no sale con Tab y vuelve al cerrar con Escape', inside.every(Boolean) && back === 'project', JSON.stringify({ fuera: inside.indexOf(false), back }));

  // ── Ventana estrecha: 1280 al 200 % son 640 px. La barra superior pasa a otra línea, nada se corta ─
  for (const width of [1078, 900, 640]) {
    await h.viewport(width, 620);
    await h.sleep(200);
    const cut = await h.eval(`return [...document.querySelectorAll('.topbar *')].filter((n) => { const b = n.getBoundingClientRect(); return b.width > 0 && (b.right > innerWidth + 1 || b.bottom > document.querySelector('.topbar').getBoundingClientRect().bottom + 1); }).slice(0, 4).map((n) => n.tagName + '#' + n.id + '.' + n.className)`);
    ok(`a ${width} px la barra superior se ve entera`, cut.length === 0, cut.join(' | '));
    if (shots) await h.screenshot(path.join(shots, `a11y-w${width}.png`));
  }
  const errs = h.errors();
  ok('sin excepciones ni console.error', errs.length === 0, JSON.stringify(errs.slice(0, 3)));
} finally {
  await h.close();
}

console.log(failed ? `\n${failed} fallos` : '\nTodo correcto');
process.exit(failed ? 1 : 0);
