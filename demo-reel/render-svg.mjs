// SVG frame renderer fallback: node render-svg.mjs [fps] [dur]
// emits SVG frames to demo-reel/svgframes/ (rasterize with rsvg-convert, then ffmpeg)
import { writeFileSync, mkdirSync, rmSync } from 'node:fs';

const DIR = '/data/user/0/com.oc.ide/files/OpenCode/demo-reel';
const FPS = +(process.argv[2] || 30);
const DUR = +(process.argv[3] || 15);
const OUT = `${DIR}/svgframes`;
rmSync(OUT, { recursive: true, force: true });
mkdirSync(OUT, { recursive: true });

const clamp = (x, a, b) => Math.max(a, Math.min(b, x));
const ease = x => 1 - Math.pow(1 - clamp(x, 0, 1), 3);
const backOut = x => { x = clamp(x, 0, 1); const c1 = 1.70158, c3 = c1 + 1; return 1 + c3 * Math.pow(x - 1, 3) + c1 * Math.pow(x - 1, 2); };
const rnd = n => { const s = Math.sin(n * 127.1 + 311.7) * 43758.5453; return s - Math.floor(s); };
const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;');

const F = `font-family="DejaVu Sans, Noto Sans, Roboto, sans-serif" font-weight="900"`;
const W = 1080, H = 1920;

function txt(x, y, size, fill, str, extra = '') {
  return `<text x="${x}" y="${y}" font-size="${size}" fill="${fill}" text-anchor="middle" ${F} ${extra}>${esc(str)}</text>`;
}
function centered(x, y, size, fill, str, extra = '', anchor = 'middle') {
  return `<text x="${x}" y="${y}" font-size="${size}" fill="${fill}" text-anchor="${anchor}" dominant-baseline="central" ${F} ${extra}>${esc(str)}</text>`;
}

function frame(T) {
  const beatPulse = 1 + 0.05 * Math.exp(-((T % 0.46875) * 20));
  const b1x = Math.sin(T * 0.9) * 120, b1y = Math.cos(T * 0.7) * 100, b1s = 1 + 0.15 * Math.sin(T * 1.3);
  const b2x = Math.cos(T * 0.8) * 140, b2y = Math.sin(T * 0.6) * 120, b2s = 1 + 0.12 * Math.cos(T * 1.1);
  const b3x = Math.sin(T * 1.1 + 1) * 100, b3y = Math.cos(T * 0.9 + 2) * 90;
  const gx = (T * 90) % 90, gy = (T * 140) % 90;
  const nx = (rnd(T * 13) - 0.5) * 60, ny = (rnd(T * 17 + 5) - 0.5) * 60;
  const progress = clamp(T / DUR, 0, 1);
  const sec = Math.floor(T);

  const shake = (amp, f = 31) => `translate(${(rnd(T * f) - 0.5) * amp} ${(rnd(T * f + 9) - 0.5) * amp})`;
  const glitchX = (amt) => (rnd(T * 91) - 0.5) * amt;
  const skew = (amt) => (rnd(T * 57) - 0.5) * amt * 0.4;

  let body = '';
  let id = 0;

  const scene = (s, e, build) => { if (T >= s && T < e) { id++; body = build((T - s) / (e - s)); } };

  // backgrounds
  let defs = `
    <filter id="blur1" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="110"/></filter>
    <filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="18" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
    <filter id="noiseF"><feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="2"/><feColorMatrix type="matrix" values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 0.08 0"/></filter>
    <linearGradient id="grad" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#00e5ff"/><stop offset="1" stop-color="#ff2e93"/></linearGradient>
    <linearGradient id="gradV" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#00e5ff"/><stop offset="0.6" stop-color="#7c3aed"/><stop offset="1" stop-color="#ff2e93"/></linearGradient>
    <linearGradient id="bannerG" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#ff2e93"/><stop offset="1" stop-color="#ff7a00"/></linearGradient>
    <radialGradient id="vig" cx="50%" cy="45%" r="75%"><stop offset="0.35" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity="0.65"/></radialGradient>
  `;

  let bg = `<rect width="${W}" height="${H}" fill="#080814"/>
    <g filter="url(#blur1)">
      <circle cx="200" cy="300" r="450" fill="#ff2e93" transform="translate(${b1x} ${b1y}) translate(200 300) scale(${b1s}) translate(-200 -300)"/>
      <circle cx="880" cy="950" r="450" fill="#00e5ff" transform="translate(${b2x} ${b2y}) translate(880 950) scale(${b2s}) translate(-880 -950)"/>
      <circle cx="340" cy="1670" r="400" fill="#7c3aed" transform="translate(${b3x} ${b3y})"/>
    </g>
    <g stroke="#ffffff" stroke-opacity="0.05" stroke-width="1">`;
  for (let x = gx - 90; x < W; x += 90) bg += `<line x1="${x}" y1="0" x2="${x}" y2="${H}"/>`;
  for (let y = gy - 90; y < H; y += 90) bg += `<line x1="0" y1="${y}" x2="${W}" y2="${y}"/>`;
  bg += `</g>
    <rect width="${W}" height="${H}" fill="url(#vig)"/>
    <rect x="0" y="0" width="${W * progress}" height="16" fill="url(#grad)" rx="8"/>
    <g ${F} font-size="34" fill="#fff" opacity="0.9">
      <rect x="60" y="50" width="190" height="70" rx="35" fill="#fff" fill-opacity="0.14" stroke="#fff" stroke-opacity="0.35" stroke-width="2"/>
      <text x="155" y="88" text-anchor="middle" dominant-baseline="central" letter-spacing="2">REELS</text>
      <rect x="860" y="50" width="160" height="70" rx="35" fill="#fff" fill-opacity="0.14" stroke="#fff" stroke-opacity="0.35" stroke-width="2"/>
      <text x="940" y="88" text-anchor="middle" dominant-baseline="central">0:${String(sec).padStart(2, '0')}</text>
    </g>`;

  // SVG text with gradient fill helper
  const gTxt = (x, y, size, str, attrs = '') =>
    `<text x="${x}" y="${y}" font-size="${size}" fill="url(#grad)" text-anchor="middle" dominant-baseline="central" ${F} ${attrs}>${esc(str)}</text>`;

  scene(0, 2.4, lt => {
    const p = backOut(lt / 0.25);
    const s = (0.6 + 0.4 * p) * beatPulse;
    const a = bumpS(lt, 0.01, 0.3), b = bumpS(lt, 0.22, 0.3);
    const so = ease((lt - 0.8) / 0.3);
    return `<g transform="translate(540 960) rotate(${(1 - p) * 6}) scale(${s}) translate(-540 -960)"><g transform="${shake(26)}">
      ${centered(540, 430, 46, '#00e5ff', 'POV: YOU WANT VIRAL', 'letter-spacing="8"')}
      <g transform="translate(540 720) scale(${a}) translate(-540 -720)">${gTxt(540, 720, 230, 'STOP')}</g>
      <g transform="translate(540 990) scale(${b}) translate(${640 - 540} 0) translate(-540 -990)">${centered(540, 990, 230, 'none', 'SCROLL', 'stroke="#ffffff" stroke-width="6"')}</g>
      <g opacity="${so}" transform="translate(0 ${(1 - so) * 60})">${centered(540, 1280, 54, '#ffe9f6', 'THIS CHANGES EVERYTHING')}</g>
    </g></g>`;
  });

  scene(2.4, 5.2, lt => {
    const h = backOut(lt / 0.3);
    let cards = '';
    const items = [['1', 'HOOK IN 1s', 'stop the thumb instantly'], ['2', 'FAST CUTS', 'new frame every 0.8s'], ['3', 'SEND CTA', 'end with one clear ask']];
    items.forEach(([n, title, sub], i) => {
      const a = backOut((lt - 0.35 - i * 0.35) / 0.3);
      const op = clamp((lt - 0.35 - i * 0.35) / 0.15, 0, 1);
      const y = 830 + i * 250;
      const dx = (1 - a) * 700;
      const rot = (1 - a) * (i % 2 ? 6 : -6);
      cards += `<g opacity="${op}" transform="translate(${dx} ${y}) rotate(${rot} 400 0)">
        <rect x="140" y="0" width="800" height="210" rx="36" fill="#ffffff" fill-opacity="0.09" stroke="#ffffff" stroke-opacity="0.28" stroke-width="3"/>
        <circle cx="235" cy="105" r="55" fill="url(#grad)"/>
        ${centered(235, 105, 64, '#fff', n)}
        <text x="330" y="88" font-size="56" fill="#fff" ${F} dominant-baseline="central">${esc(title)}</text>
        <text x="330" y="150" font-size="36" fill="#cfe9ff" font-family="DejaVu Sans, Noto Sans, Roboto, sans-serif" font-weight="700" dominant-baseline="central">${esc(sub)}</text>
      </g>`;
    });
    return `<g transform="${shake(10)}">
      ${centered(540, 420, 46, '#00e5ff', 'THE FORMULA', 'letter-spacing="8"')}
      <g transform="translate(540 630) scale(${h}) translate(-540 -630)">${gTxt(540, 630, 190, '3 SECRETS')}</g>
      ${cards}
    </g>`;
  });

  scene(5.2, 7.8, lt => {
    const z = glitchX(lt < 0.12 || (lt > 0.45 && lt < 0.5) ? 40 : 0);
    const sk = glitchX(lt < 0.12 || (lt > 0.45 && lt < 0.5) ? 40 : 0) * 0.4;
    const x1 = (1 - backOut(lt / 0.25)) * -800, x2 = (1 - backOut((lt - 0.2) / 0.25)) * 800;
    const so = ease((lt - 0.6) / 0.25), ban = bumpS(lt, 0.95, 0.3);
    return `<g transform="scale(${(1 + 0.04 * lt).toFixed(4)}) translate(${540 * (1 - (1 + 0.04 * lt))} ${960 * (1 - (1 + 0.04 * lt))})"><g transform="${shake(14)}">
      ${centered(540, 430, 46, '#00e5ff', 'WORKFLOW', 'letter-spacing="8"')}
      <g transform="translate(${-30 + x1 + z} 0) skewX(${sk})">${centered(540, 700, 190, 'none', 'BUILD', 'stroke="#ffffff" stroke-width="6"')}</g>
      <g transform="translate(${30 + x2} 0)">${gTxt(540, 920, 190, 'ONCE')}</g>
      <g opacity="${so}">${centered(540, 1160, 54, '#ffe9f6', 'auto-generate reels daily')}</g>
      <g transform="translate(540 1350) rotate(-3) scale(${ban}) translate(-540 -1350)">
        <rect x="200" y="1300" width="680" height="100" rx="24" fill="url(#bannerG)"/>
        ${centered(540, 1350, 56, '#fff', 'ZERO EDITING SKILL')}
      </g>
    </g></g>`;
  });

  scene(7.8, 10.6, lt => {
    const h = backOut(lt / 0.3);
    const hs = [0.18, 0.3, 0.46, 0.68, 0.95];
    const gap = 34, bw = (800 - gap * 4) / 5, x0 = 140, baseY = 1230;
    let bars = '';
    hs.forEach((hv, i) => {
      const g = ease((lt - 0.2 - i * 0.1) / 0.5);
      const bh = Math.max(6, hv * 420 * g);
      bars += `<rect x="${x0 + i * (bw + gap)}" y="${baseY - bh}" width="${bw}" height="${bh}" rx="24" fill="url(#gradV)" filter="url(#glow)"/>`;
    });
    const val = Math.floor(ease((lt - 0.2) / 1.6) * 128000);
    return `<g transform="${shake(12)}">
      ${centered(540, 430, 46, '#00e5ff', 'THE RESULT', 'letter-spacing="8"')}
      <g transform="translate(540 660) scale(${h}) translate(-540 -660)">
        ${centered(540, 660, 190, '#fff', 'NEXT')}
        ${gTxt(540, 890, 190, 'LEVEL')}
      </g>
      ${bars}
      ${gTxt(540, 1500, 150, val.toLocaleString('en-US'), 'letter-spacing="-5"')}
    </g>`;
  });

  scene(10.6, 12.6, lt => {
    const sh = 22 * Math.max(0, 1 - lt * 0.9);
    const g = lt < 0.18 || (lt > 0.55 && lt < 0.62) ? 60 : 0;
    const ban = bumpS(lt, 0.7, 0.3);
    return `<g transform="${shake(sh)}">
      ${centered(540, 450, 46, '#00e5ff', 'ONE COMMAND', 'letter-spacing="8"')}
      <g transform="translate(${-30 + glitchX(g)} 0)">${centered(540, 760, 230, '#fff', 'MAKE')}</g>
      <g transform="translate(${30 + glitchX(g)} 0)">${gTxt(540, 1010, 230, 'REELS')}</g>
      <g transform="translate(540 1300) scale(${ban}) translate(-540 -1300)">
        <rect x="200" y="1250" width="680" height="100" rx="24" fill="url(#bannerG)"/>
        ${centered(540, 1300, 56, '#fff', '15s · 9:16 · 1080p')}
      </g>
    </g>`;
  });

  scene(12.6, 15.01, lt => {
    const c1 = backOut(lt / 0.3), c2 = backOut((lt - 0.15) / 0.3), ar = backOut((lt - 0.4) / 0.3);
    const bob = Math.sin(T * 7) * 22, ho = ease((lt - 0.8) / 0.3);
    return `<g transform="${shake(8)}">
      ${centered(540, 420, 46, '#00e5ff', 'SAVE THIS', 'letter-spacing="8"')}
      <g transform="translate(540 680) scale(${c1}) translate(-540 -680)">${centered(540, 680, 170, '#fff', 'FOLLOW')}</g>
      <g transform="translate(540 910) scale(${c2}) translate(-540 -910)">${centered(540, 910, 150, 'none', 'PART 2', 'stroke="#ffffff" stroke-width="6"')}</g>
      <g transform="translate(0 ${bob})">${gTxt(540, 1200, 140, '↓', 'transform="translate(540 1200) scale(' + ar + ') translate(-540 -1200)"')}</g>
      <g opacity="${ho}">${centered(540, 1450, 52, '#00e5ff', '@your.handle')}</g>
    </g>`;
  });

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">
  <defs>${defs}</defs>
  ${bg}
  <g>${body}</g>
</svg>`;
}

function bumpS(lt, at, dur = 0.28) { return backOut((lt - at) / dur); }

const total = FPS * DUR;
for (let i = 0; i < total; i++) {
  const t = i / FPS;
  writeFileSync(`${OUT}/f_${String(i).padStart(4, '0')}.svg`, frame(t));
  if (i % 45 === 0) console.log('svg frame', i);
}
console.log('done', total);
