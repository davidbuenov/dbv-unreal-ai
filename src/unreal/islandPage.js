// =============================================================================
// DBV Unreal AI — Ficha de una isla de UEFN para el Creator Portal
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-155
//
// La IA escribe la ficha en `dbv-unreal-ai/publish/ficha.md` (Markdown editable, `PAGE_TEMPLATE`) y la vista la lee
// por campos para copiarlos uno a uno al formulario del Creator Portal:
//   · Un `## Campo` por cada dato del formulario (Game Details), en español o en inglés, y dentro `### ES` y `### EN`.
//     Si un campo no tiene idiomas, el texto vale para los dos.
//   · Límites: hasta 4 etiquetas (Epic, «Game Details screen»). Los de caracteres del título y la descripción no se
//     han podido verificar en la documentación (2026-12-17): no se comprueban ni se inventan.
//   · Las atribuciones salen de la Biblioteca (lo enviado a este proyecto) y pueden faltar assets.

const FIELDS = {
  title: ['título', 'titulo', 'title'],
  description: ['descripción', 'descripcion', 'description'],
  genre: ['género', 'genero', 'genre'],
  tags: ['etiquetas', 'tags', 'island tags'],
  instructions: ['instrucciones', 'cómo jugar', 'como jugar', 'how to play', 'instructions'],
};
export const PAGE_FIELDS = Object.keys(FIELDS);
export const MAX_TAGS = 4;
const LANGS = { es: ['es', 'español', 'espanol', 'spanish'], en: ['en', 'inglés', 'ingles', 'english'] };

/** La forma que la IA debe usar al escribir `publish/ficha.md`. */
export const PAGE_TEMPLATE = ['# Ficha de la isla', '', '## Título', '### ES', '…', '### EN', '…', '', '## Descripción', '### ES', '…', '### EN', '…', '', '## Género', '…', '', '## Etiquetas', '- …', '', '## Instrucciones', '### ES', '…', '### EN', '…'].join('\n');

const fieldOf = (heading) => Object.entries(FIELDS).find(([, names]) => names.includes(heading.trim().toLowerCase()))?.[0] ?? null;
const langOf = (heading) => Object.entries(LANGS).find(([, names]) => names.includes(heading.trim().toLowerCase()))?.[0] ?? null;

/** Las líneas de lista (`- a`, `* b`) o, si no hay, las separadas por comas. */
function tagsOf(text) {
  const lines = text.split('\n').map((line) => line.trim()).filter(Boolean);
  const listed = lines.filter((line) => /^[-*]\s+/.test(line)).map((line) => line.replace(/^[-*]\s+/, '').trim());
  return (listed.length ? listed : lines.join(',').split(',')).map((tag) => tag.trim()).filter(Boolean);
}

/**
 * Lee la ficha por campos y dice qué falta o se pasa.
 * @param {string} markdown
 * @returns {{fields: Record<string, {es: string, en: string}>, tags: {es: string[], en: string[]}, problems: {field: string, kind: 'missing'|'tooMany', lang?: string}[]}}
 */
export function parsePage(markdown) {
  const fields = Object.fromEntries(PAGE_FIELDS.map((id) => [id, { es: '', en: '' }]));
  let field = null;
  let lang = null;
  const buffer = [];
  const flush = () => {
    const text = buffer.splice(0).join('\n').trim();
    if (!field || !text) return;
    for (const target of lang ? [lang] : ['es', 'en']) fields[field][target] = fields[field][target] ? `${fields[field][target]}\n${text}` : text;
  };
  for (const line of String(markdown ?? '').replace(/\r/g, '').split('\n')) {
    const h2 = /^##\s+(.+)$/.exec(line);
    const h3 = /^###\s+(.+)$/.exec(line);
    if (h2 && !h3) {
      flush();
      field = fieldOf(h2[1]);
      lang = null;
    } else if (h3) {
      flush();
      lang = langOf(h3[1]);
    } else if (!/^#\s/.test(line)) buffer.push(line);
  }
  flush();
  const tags = { es: tagsOf(fields.tags.es), en: tagsOf(fields.tags.en) };
  const problems = [];
  for (const id of PAGE_FIELDS) for (const target of ['es', 'en']) if (!fields[id][target]) problems.push({ field: id, kind: 'missing', lang: target });
  for (const target of ['es', 'en']) if (tags[target].length > MAX_TAGS) problems.push({ field: 'tags', kind: 'tooMany', lang: target });
  return { fields, tags, problems };
}

const normal = (path) => String(path ?? '').replace(/\\/g, '/').replace(/\/+$/, '').toLowerCase();

/** ¿`sent` (lo guardado al enviar un asset) es este proyecto? Puede ser el `.uefnproject` o su carpeta. */
function sameProject(sent, projectPath) {
  const [a, b] = [normal(sent), normal(projectPath)];
  const dir = b.replace(/\/[^/]*\.uefnproject$/, '');
  return Boolean(a) && (a === b || a === dir || a.startsWith(`${dir}/`));
}

/**
 * Assets de terceros que la app sabe que se usaron en el proyecto: los de Fab (con vendedor y enlace) y los
 * generados o importados con la Biblioteca. Puede faltar lo que no pasó por la app.
 * @param {object[]} entries de `library_list`
 * @param {string} projectPath
 * @returns {{name: string, provider: string, seller: string, url: string}[]}
 */
export function attributions(entries, projectPath) {
  return (entries ?? [])
    .filter((entry) => (entry.sentTo ?? []).some((sent) => sameProject(sent.project, projectPath)))
    .map((entry) => ({ name: entry.name, provider: entry.provider, seller: entry.output?.sellerName ?? '', url: entry.output?.fabUrl ?? '' }));
}
