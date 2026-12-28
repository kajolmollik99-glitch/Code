#!/usr/bin/env node
// inferway-picker.js — Interactive model picker for the Inferway API smoke test
//
// Shows the models returned by GET /v1/models (fetched live, with context_length),
// lets you pick one by number, then runs the streaming smoke test.
// INFERWAY_API_KEY is loaded from .env automatically (or your shell env).

const https = require('https');
const fs = require('fs');
const path = require('path');
const readline = require('readline');

const BASE_URL = 'https://api.inferway.ai/v1';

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
  console.error('Add INFERWAY_API_KEY=... to .env (listed in .gitignore) or export it.');
  process.exit(1);
}

function sleep(ms) { return new Promise((r) => setTimeout(r, ms)); }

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
      res.on('end', () => resolve({ status: res.statusCode, body: data }));
    });
    req.on('error', reject);
    if (body) req.write(JSON.stringify(body));
    req.end();
  });
}

async function requestWithRetry(path, method, body) {
  let lastErr;
  for (let attempt = 0; attempt <= 2; attempt++) {
    try {
      const res = await request(path, method, body);
      if (res.status >= 200 && res.status < 300) return res;
      let code = null;
      try {
        const parsed = JSON.parse(res.body);
        code = parsed.error?.code ?? parsed.error?.type ?? null;
      } catch (e) { /* ignore */ }
      const err = new Error(`HTTP ${res.status}` + (code ? ` — error code: ${code}` : ''));
      err.status = res.status;
      err.code = code;
      err.body = res.body;
      throw err;
    } catch (err) {
      lastErr = err;
      if (err.status && err.status >= 400 && err.status < 500 && err.status !== 429) throw err;
      if (attempt < 2) await sleep(1000 * (attempt + 1));
    }
  }
  throw lastErr;
}

async function runSmokeTest(modelId, prompt) {
  const modelsRes = await requestWithRetry('/models', 'GET');
  const models = JSON.parse(modelsRes.body).data;
  const model = models.find((m) => m.id === modelId);
  if (!model) throw new Error(`Model "${modelId}" not found`);

  const contextLength = model.context_length;
  const maxTokens = Math.min(128, contextLength);

  console.log(`\nModel: ${modelId}`);
  console.log(`context_length (from API): ${contextLength}`);
  console.log(`max_tokens: ${maxTokens}`);
  console.log('--- streaming response ---');

  const chatRes = await requestWithRetry('/chat/completions', 'POST', {
    model: modelId,
    stream: true,
    max_tokens: maxTokens,
    messages: [{ role: 'user', content: prompt }],
  });

  for (const line of chatRes.body.split('\n')) {
    if (!line.startsWith('data: ')) continue;
    const payload = line.slice(6);
    if (payload === '[DONE]') break;
    try {
      const chunk = JSON.parse(payload);
      const delta = chunk.choices?.[0]?.delta;
      if (delta && delta.content) process.stdout.write(delta.content);
      if (chunk.error) {
        console.error(`\n[stream error] ${chunk.error.code ?? chunk.error.type ?? 'unknown'}: ${chunk.error.message}`);
        break;
      }
    } catch (e) { /* ignore non-JSON */ }
  }
  console.log('\n--- done ---');
}

async function main() {
  console.log('Fetching models from Inferway API...');
  const modelsRes = await requestWithRetry('/models', 'GET');
  const models = JSON.parse(modelsRes.body).data;

  // Only text/chat models
  const chatModels = models.filter((m) => m.supports_chat_completions);

  // Non-interactive: pass model number or model ID as first arg, prompt as rest
  const firstArg = process.argv[2];
  const prompt = process.argv.slice(3).join(' ') || 'Say hello in one short sentence.';

  let modelId;
  if (firstArg) {
    const num = parseInt(firstArg, 10);
    if (!isNaN(num) && num >= 1 && num <= chatModels.length) {
      modelId = chatModels[num - 1].id;
    } else {
      // Treat as a model ID
      const found = chatModels.find((m) => m.id === firstArg);
      if (!found) {
        console.error(`Model "${firstArg}" not found.`);
        process.exit(1);
      }
      modelId = firstArg;
    }
  } else {
    // Interactive mode
    console.log('\nAvailable chat models:');
    chatModels.forEach((m, i) => {
      const tag = m.self_hosted ? ' [self-hosted]' : '';
      console.log(`  ${i + 1}. ${m.id}  (context: ${m.context_length?.toLocaleString() ?? '?'})${tag}`);
    });

    const rl = readline.createInterface({ input: process.stdin, output: process.stdout });
    const answer = await new Promise((resolve) =>
      rl.question('\nPick a model by number (or "q" to quit): ', resolve)
    );
    rl.close();

    if (answer.trim().toLowerCase() === 'q') {
      console.log('Bye.');
      return;
    }

    const idx = parseInt(answer, 10) - 1;
    if (isNaN(idx) || idx < 0 || idx >= chatModels.length) {
      console.error('Invalid selection.');
      process.exit(1);
    }

    modelId = chatModels[idx].id;
  }

  console.log(`\nModel: ${modelId}`);
  console.log(`Prompt: "${prompt}"\n`);
  await runSmokeTest(modelId, prompt);
}

main().catch((err) => {
  console.error('ERROR:', err.message);
  if (err.body) console.error('Response body:', err.body);
  process.exit(1);
});
