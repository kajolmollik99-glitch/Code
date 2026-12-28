import { writeFileSync } from 'node:fs';

const SR = 44100, D = 15, N = SR * D;
const L = new Float32Array(N), R = new Float32Array(N);
const BPM = 128, beat = 60 / BPM, bar = beat * 4;

const add = (t0, dur, fn, pan = 0.5, gain = 1) => {
  const i0 = Math.floor(t0 * SR), n = Math.floor(dur * SR);
  for (let i = 0; i < n; i++) {
    const t = i / SR, idx = i0 + i;
    if (idx >= N) break;
    const v = fn(t) * gain;
    L[idx] += v * (1 - pan * 0.7);
    R[idx] += v * (pan * 0.7 + 0.3);
  }
};

const kick = (t0, g = 1) => add(t0, 0.35, t => {
  const env = Math.exp(-t * 16);
  const f = 48 + 110 * Math.exp(-t * 38);
  return Math.sin(2 * Math.PI * f * t) * env * 1.1;
}, 0.5, g);

const hat = (t0, g = 0.28) => add(t0, 0.08, t => {
  let n = Math.random() * 2 - 1;
  return n * Math.exp(-t * 70);
}, 0.85, g);

const clap = (t0, g = 0.35) => add(t0, 0.2, t => {
  const env = Math.exp(-t * 22);
  const n = Math.random() * 2 - 1;
  return (n * 0.7 + Math.sin(2 * Math.PI * 190 * t) * 0.4) * env;
}, 0.4, g);

// rising synth stab notes (minor-ish tension)
const notes = [110, 110, 130.81, 146.83, 110, 110, 164.81, 146.83];
const stab = (t0, f, dur = 0.22, g = 0.22) => add(t0, dur, t => {
  const env = Math.min(1, t * 400) * Math.exp(-t * 14);
  const saw = ((t * f) % 1) * 2 - 1;
  return (saw * 0.45 + Math.sin(2 * Math.PI * f * t) * 0.6) * env;
}, 0.3, g);

const riser = (t0, dur, g = 0.25) => add(t0, dur, t => {
  const p = t / dur;
  const n = Math.random() * 2 - 1;
  const f = 200 + p * p * 1400;
  return (n * 0.6 + Math.sin(2 * Math.PI * f * t) * 0.3) * p * p;
}, 0.5, g);

// schedule
for (let b = 0; b * beat < D; b++) {
  const t = b * beat;
  kick(t, 0.95);
  if (b % 2 === 1) clap(t, 0.42);
  hat(t + beat / 2, 0.24);
  if (b % 4 === 3) hat(t + beat * 0.75, 0.18);
  stab(t + beat / 2, notes[b % notes.length], 0.2, 0.2);
  if (b % 4 === 0) stab(t, notes[(b + 3) % notes.length], 0.3, 0.24);
}
// drop-out before final CTA then riser into it
riser(11.8, 0.8, 0.32);
// hook impact
add(0, 0.5, t => Math.sin(2 * Math.PI * (80 * Math.exp(-t * 10) + 40) * t) * Math.exp(-t * 8), 0.5, 0.8);
// whoosh at scene cuts
[2.4, 5.2, 7.8, 10.6, 12.6].forEach(tc => add(tc - 0.25, 0.3, t => {
  const p = t / 0.3; let n = Math.random() * 2 - 1;
  return n * Math.sin(Math.PI * p) * 0.5;
}, 0.5, 0.35));

// master: soft clip + fade tail
let peak = 0;
for (let i = 0; i < N; i++) {
  const fade = i > N - SR * 0.4 ? (N - i) / (SR * 0.4) : 1;
  L[i] = Math.tanh(L[i] * 0.9) * fade;
  R[i] = Math.tanh(R[i] * 0.9) * fade;
  peak = Math.max(peak, Math.abs(L[i]), Math.abs(R[i]));
}
console.log('peak', peak.toFixed(3));

// write 16-bit stereo WAV
const buf = Buffer.alloc(44 + N * 4);
buf.write('RIFF', 0); buf.writeUInt32LE(36 + N * 4, 4); buf.write('WAVE', 8);
buf.write('fmt ', 12); buf.writeUInt32LE(16, 16); buf.writeUInt16LE(1, 20);
buf.writeUInt16LE(2, 22); buf.writeUInt32LE(SR, 24); buf.writeUInt32LE(SR * 4, 28);
buf.writeUInt16LE(4, 32); buf.writeUInt16LE(16, 34);
buf.write('data', 36); buf.writeUInt32LE(N * 4, 40);
for (let i = 0; i < N; i++) {
  buf.writeInt16LE(Math.round(Math.max(-1, Math.min(1, L[i])) * 32767), 44 + i * 4);
  buf.writeInt16LE(Math.round(Math.max(-1, Math.min(1, R[i])) * 32767), 46 + i * 4);
}
writeFileSync('/data/user/0/com.oc.ide/files/OpenCode/demo-reel/audio.wav', buf);
console.log('audio.wav written');
