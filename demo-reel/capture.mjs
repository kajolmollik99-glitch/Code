import { execFileSync } from 'node:child_process';
import { mkdirSync, rmSync } from 'node:fs';

const CHROME = '/data/user/0/com.oc.ide/files/usr/bin/chromium';
const DIR = '/data/user/0/com.oc.ide/files/OpenCode/demo-reel';
const FRAMES = `${DIR}/frames`;
const FPS = 30;
const DUR = 15;
const TOTAL = FPS * DUR;

rmSync(FRAMES, { recursive: true, force: true });
mkdirSync(FRAMES, { recursive: true });

for (let i = 0; i < TOTAL; i++) {
  const t = (i / FPS).toFixed(4);
  const out = `${FRAMES}/f_${String(i).padStart(4, '0')}.png`;
  execFileSync(CHROME, [
    '--headless=new',
    '--no-sandbox',
    '--disable-gpu',
    '--hide-scrollbars',
    '--force-device-scale-factor=1',
    '--window-size=1080,1920',
    '--virtual-time-budget=1500',
    `--screenshot=${out}`,
    `file://${DIR}/reel.html?t=${t}`,
  ], { stdio: 'ignore', env: { ...process.env, HOME: '/data/user/0/com.oc.ide/files' } });
  if (i % 30 === 0) console.log(`frame ${i}/${TOTAL}`);
}
console.log('done');
