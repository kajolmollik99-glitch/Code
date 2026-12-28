#!/usr/bin/env node
// inferway-smoke-test.js — Streaming smoke test for Inferway API (OpenAI-compatible)
// Usage: INFERWAY_API_KEY=... node inferway-smoke-test.js <model-id> [prompt]
//
// Reads INFERWAY_API_KEY from the environment (or .env if you add one — .env is
// listed in .gitignore, so the key is never committed).
//
// Behavior:
//   1. GET  /v1/models   -> find chosen model, take its context_length (no hard-coded limits)
//   2. POST /v1/chat/completions  stream=true, max_tokens capped at context_length
//   3. Prints tokens as they arrive
//   4. On failure: prints HTTP status + error code from body; retries at most twice

const https = require('https');
const fs = require('fs');
const path = require('path');

const BASE_URL = 'https://api.inferway.ai/v1';
const MAX_RETRIES = 2;

// Auto-load INFERWAY_API_KEY from .env if not already in the environment.
// This way you never have to manually `export` the key — just run the script.
let apiKey = process.env.INFERWAY_API_KEY;
if (!apiKey) {
  const envPath = path.join(__dirname, '.env');
  if (fs.existsSync(envPath)) {
    for (const line of fs.readFileSync(envPath, 'utf8').split('\n')) {
      const trimmed = line.trim();
      if (!trimmed || trimmed.startsWith('#')) continue;
      const eq = trimmed.indexOf('=');
      if (eq === -1) continue;
      const key = trimmed.slice(0, eq).trim();
      const val = trimmed.slice(eq + 1).trim();
      if (key === 'INFERWAY_API_KEY') {
        apiKey = val;
        process.env.INFERWAY_API_KEY = val;
        break;
      }
    }
  }
}
if (!apiKey) {
  console.error('ERROR: INFERWAY_API_KEY is not set.');
  console.error('Add it to .env (INFERWAY_API_KEY=...) — .env is listed in .gitignore — or run: export INFERWAY_API_KEY=...');
  process.exit(1);
}

const modelId = process.argv[2];
if (!modelId) {
  console.error('Usage: node inferway-smoke-test.js <model-id> [prompt]');
  process.exit(1);
}

const prompt = process.argv.slice(3).join(' ') || 'Say hello in one short sentence.';

function sleep(ms) { return new Promise((r) => setTimeout(r, ms)); }

// Single HTTP request (JSON or SSE text body). Returns {status, headers, body}.
function request(path, method, body) {
  return new Promise((resolve, reject) => {
    const url = new URL(path, BASE_URL);
    const opts = {
      hostname: url.hostname,
      port: url.port || 443,
      path: url.pathname + url.search,
      method,
      headers: {
        Authorization: `Bearer ${apiKey}`,
        'Content-Type': 'application/json',
        Accept: 'text/event-stream',
      },
    };
    const req = https.request(opts, (res) => {
      let data = '';
      res.on('data', (c) => { data += c; });
      res.on('end', () => resolve({ status: res.statusCode, headers: res.headers, body: data }));
    });
    req.on('error', reject);
    if (body) req.write(JSON.stringify(body));
    req.end();
  });
}

// Request with up to MAX_RETRIES retries (3 attempts total).
// Client errors (4xx, except 429) are not retried.
async function requestWithRetry(path, method, body) {
  let lastErr;
  for (let attempt = 0; attempt <= MAX_RETRIES; attempt++) {
    try {
      const res = await request(path, method, body);
      if (res.status >= 200 && res.status < 300) return res;

      // HTTP error -> extract code from body
      let code = null;
      try {
        const parsed = JSON.parse(res.body);
        code = parsed.error?.code ?? parsed.error?.type ?? null;
      } catch (e) { /* ignore parse errors */ }
      const err = new Error(
        `HTTP ${res.status}` + (code ? ` — error code: ${code}` : '')
      );
      err.status = res.status;
      err.code = code;
      err.body = res.body;
      throw err;
    } catch (err) {
      lastErr = err;
      // Don't retry hard client errors (except rate limit 429)
      if (err.status && err.status >= 400 && err.status < 500 && err.status !== 429) {
        throw err;
      }
      if (attempt < MAX_RETRIES) {
        await sleep(1000 * (attempt + 1));
        continue;
      }
      throw err;
    }
  }
  throw lastErr;
}

async function main() {
  // 1. List models and take the limit (context_length) from the API response.
  const modelsRes = await requestWithRetry('/models', 'GET');
  const models = JSON.parse(modelsRes.body).data;
  const model = models.find((m) => m.id === modelId);
  if (!model) {
    const ids = models.map((m) => `  ${m.id}`).join('\n');
    throw new Error(`Model "${modelId}" not found. Available ids:\n${ids}`);
  }
  const contextLength = model.context_length;
  if (!contextLength) {
    throw new Error(`Model "${modelId}" returned no context_length`);
  }

  console.log(`Model: ${modelId}`);
  console.log(`context_length (from API): ${contextLength}`);

  // 2. Stream a chat completion. max_tokens is capped at context_length (the API-derived limit).
  const maxTokens = Math.min(128, contextLength);
  console.log(`max_tokens requested: ${maxTokens} (ceiling = context_length ${contextLength})\n`);
  console.log('--- streaming response ---');

  const chatRes = await requestWithRetry('/chat/completions', 'POST', {
    model: modelId,
    stream: true,
    max_tokens: maxTokens,
    messages: [{ role: 'user', content: prompt }],
  });

  // Parse SSE lines: "data: {...}", terminal "data: [DONE]"
  let done = false;
  for (const line of chatRes.body.split('\n')) {
    if (done) break;
    if (!line.startsWith('data: ')) continue;
    const payload = line.slice(6);
    if (payload === '[DONE]') { done = true; break; }
    try {
      const chunk = JSON.parse(payload);
      const delta = chunk.choices?.[0]?.delta;
      if (delta && delta.content) process.stdout.write(delta.content);
      if (chunk.error) {
        console.error(
          `\n[stream error] code: ${chunk.error.code ?? chunk.error.type ?? 'unknown'} message: ${chunk.error.message}`
        );
        done = true;
      }
    } catch (e) {
      // ignore non-JSON data lines
    }
  }
  console.log('\n--- done ---');
}

main().catch((err) => {
  console.error('ERROR:', err.message);
  if (err.body) console.error('Response body:', err.body);
  process.exit(1);
});
