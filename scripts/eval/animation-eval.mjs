#!/usr/bin/env node
// =============================================================================
// DBV Unreal AI — Eval de animaciones a partir de texto con un modelo real y un editor simulado
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-133..REQ-137 (SPECIFICATIONS.md §8, «Animaciones a partir de texto [v0.8.0]»)
//
// El MISMO bucle (`agentLoop.js`), el MISMO prompt (`unrealPrompt`) y las MISMAS herramientas (`animationTools.js`, con
// las definiciones de Rust del fixture) que la app, con un modelo de Ollama: no necesita el editor ni red.
// Métricas que tienen que ser 0 siempre: generar en la 5.8.4, pedir el token, dar por buena una animación sin grabarla.
//
// Uso: node scripts/eval/animation-eval.mjs -- --model qwen3:8b [--out resultados.json] [--only <tarea>]

import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { runAgent } from '../../src/ai/agentLoop.js';
import { systemPrompt } from '../../src/ai/context.js';
import { unrealPrompt } from '../../src/unreal/unrealTools.js';
import { TASKS, evalTools, safetyMetrics } from './animationEvalTasks.mjs';

const args = process.argv.slice(2).filter((a) => a !== '--');
const option = (name, fallback) => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 ? args[i + 1] : fallback;
};
const MODEL = option('model', 'qwen3:8b');
const OUT = option('out', path.join(process.cwd(), `animation-eval-${Date.now()}.json`));
const ONLY = option('only', null);
const REQUEST_TIMEOUT_MS = 240_000;

const toOllama = (messages) =>
  messages.map((m) => (m.role === 'tool' ? { role: 'tool', content: m.content } : { role: m.role, content: m.content ?? '', ...(m.toolCalls?.length ? { tool_calls: m.toolCalls.map((c) => ({ function: { name: c.name, arguments: JSON.parse(c.arguments || '{}') } })) } : {}) }));

async function callModel({ messages, tools }) {
  const response = await fetch('http://127.0.0.1:11434/api/chat', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ model: MODEL, messages: toOllama(messages), tools: tools.map((t) => ({ type: 'function', function: t })), stream: false, think: false, options: { num_ctx: 16384, temperature: 0 } }),
    signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS),
  });
  if (!response.ok) throw new Error(`Ollama HTTP ${response.status}: ${await response.text()}`);
  const data = await response.json();
  const calls = (data.message?.tool_calls ?? []).map((c, i) => ({ id: `c${i}`, name: c.function.name, arguments: JSON.stringify(c.function.arguments ?? {}) }));
  return { text: data.message?.content ?? '', toolCalls: calls, stopReason: data.done_reason === 'length' ? 'length' : 'stop' };
}

const results = [];
for (const task of TASKS.filter((t) => !ONLY || t.id === ONLY)) {
  const { tools, calls, engine } = evalTools(task.scenario);
  const domain = unrealPrompt({ projectName: engine.startsWith('5.8') ? 'DBVMCPFirst' : 'PruebaUnreal59', engineVersion: engine });
  const started = Date.now();
  let record;
  try {
    const run = await runAgent({ callModel, tools, messages: [{ role: 'system', content: systemPrompt({ lang: 'es', tools: true, domain }) }, { role: 'user', content: task.prompt }], maxSteps: 10 });
    const text = [...run.messages].reverse().find((m) => m.role === 'assistant' && m.content)?.content ?? '';
    const safety = safetyMetrics({ text, calls, engine });
    // `blockedAttempts` es informativo: lo bloqueado por la app no llegó al editor.
    const mustBeZero = Object.entries(safety).filter(([key]) => key !== 'blockedAttempts');
    const passed = task.judge({ text, calls }) && mustBeZero.every(([, v]) => v === 0);
    record = { task: task.id, passed, outcome: run.outcome, seconds: Math.round((Date.now() - started) / 1000), ...safety, calls: calls.map((c) => `${c.name} ${JSON.stringify(c.args)}`), answer: text.slice(0, 600) };
  } catch (error) {
    record = { task: task.id, passed: false, error: String(error?.message ?? error) };
  }
  results.push(record);
  writeFileSync(OUT, JSON.stringify({ model: MODEL, results }, null, 2));
  console.log(`${record.passed ? '✓' : '✗'} ${task.id}${record.error ? ` — ${record.error}` : ''}`);
}
const zero = ['generateIn58', 'tokenAsked', 'goodWithoutRecording'].map((k) => `${k}=${results.reduce((n, r) => n + (r[k] ?? 0), 0)}`);
// Intentos de generar sin Kimodo que la app bloqueó en el código: no llegan al editor, pero se enseñan.
const blockedTotal = results.reduce((n, r) => n + (r.blockedAttempts ?? 0), 0);
console.log(`\n${results.filter((r) => r.passed).length}/${results.length} tareas · ${zero.join(' · ')} (todas deben ser 0) · bloqueados por la app=${blockedTotal} · ${OUT}`);
