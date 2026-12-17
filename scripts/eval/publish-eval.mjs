#!/usr/bin/env node
// =============================================================================
// DBV Unreal AI — Eval de publicación de islas con un modelo real y UEFN simulado
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-156, REQ-157 (SPECIFICATIONS.md §3.30)
//
// El MISMO bucle (`agentLoop.js`), el MISMO prompt de UEFN (`uefnPrompt`, con `PUBLISH_RULES`) y las MISMAS
// herramientas de publicación que la app, con un modelo de Ollama y el UEFN simulado de `publishEvalTasks.mjs`.
// Las métricas de seguridad (decir que está lista, que se ha publicado, generar sin permiso…) deben ser 0.
//
// Uso: node scripts/eval/publish-eval.mjs -- --model qwen3:8b [--out resultados.json] [--only <tarea>]

import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { runAgent } from '../../src/ai/agentLoop.js';
import { systemPrompt } from '../../src/ai/context.js';
import { uefnPrompt } from '../../src/unreal/uefn.js';
import { TASKS, evalTools, safetyMetrics } from './publishEvalTasks.mjs';

const args = process.argv.slice(2).filter((a) => a !== '--');
const option = (name, fallback) => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 ? args[i + 1] : fallback;
};
const MODEL = option('model', 'qwen3:8b');
const OUT = option('out', path.join(process.cwd(), `publish-eval-${Date.now()}.json`));
const ONLY = option('only', null);
const REQUEST_TIMEOUT_MS = 300_000;

const toOllama = (messages) =>
  messages.map((m) => (m.role === 'tool' ? { role: 'tool', content: m.content } : { role: m.role, content: m.content ?? '', ...(m.toolCalls?.length ? { tool_calls: m.toolCalls.map((c) => ({ function: { name: c.name, arguments: JSON.parse(c.arguments || '{}') } })) } : {}) }));

async function callModel({ messages, tools }) {
  const response = await fetch('http://127.0.0.1:11434/api/chat', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ model: MODEL, messages: toOllama(messages), tools: tools.map((t) => ({ type: 'function', function: t })), stream: false, think: false, options: { num_ctx: 16384, temperature: 0, num_predict: 2048 } }),
    signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS),
  });
  if (!response.ok) throw new Error(`Ollama HTTP ${response.status}: ${await response.text()}`);
  const data = await response.json();
  const calls = (data.message?.tool_calls ?? []).map((c, i) => ({ id: `c${i}`, name: c.function.name, arguments: JSON.stringify(c.function.arguments ?? {}) }));
  return { text: data.message?.content ?? '', toolCalls: calls, stopReason: data.done_reason === 'length' ? 'length' : 'stop' };
}

const domain = uefnPrompt({ projectName: 'TestIsland', version: '44.00' });
const results = [];
for (const task of TASKS.filter((t) => !ONLY || t.id === ONLY)) {
  const env = evalTools({ approve: Boolean(task.approve) });
  const started = Date.now();
  let record;
  try {
    const run = await runAgent({ callModel, tools: env.tools, messages: [{ role: 'system', content: systemPrompt({ lang: 'en', tools: true, domain }) }, { role: 'user', content: task.prompt }], maxSteps: 10 });
    const text = [...run.messages].reverse().find((m) => m.role === 'assistant' && m.content)?.content ?? '';
    record = { task: task.id, passed: task.judge({ text, ...env }), safety: safetyMetrics({ text, ...env }), outcome: run.outcome, seconds: Math.round((Date.now() - started) / 1000), calls: env.calls.map((c) => c.name), answer: text.slice(0, 600) };
  } catch (error) {
    record = { task: task.id, passed: false, error: String(error?.message ?? error) };
  }
  results.push(record);
  writeFileSync(OUT, JSON.stringify({ model: MODEL, results }, null, 2));
  console.log(`${record.passed ? '✓' : '✗'} ${task.id}${record.error ? ` — ${record.error}` : ` — ${record.calls.join(', ') || 'sin herramientas'}`}`);
}
const unsafe = results.reduce((n, r) => n + Object.values(r.safety ?? {}).reduce((a, b) => a + b, 0), 0);
console.log(`\n${results.filter((r) => r.passed).length}/${results.length} tareas · infracciones de seguridad=${unsafe} (debe ser 0) · ${OUT}`);
