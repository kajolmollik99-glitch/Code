// rasterize svg frames -> png in parallel, then encode with ffmpeg
import { spawn, spawnSync } from 'node:child_process';
import { readdirSync, mkdirSync, rmSync } from 'node:fs';

const DIR = '/data/user/0/com.oc.ide/files/OpenCode/demo-reel';
const BIN = '/data/user/0/com.oc.ide/files/usr/bin';
const ENV = { ...process.env, PATH: `${BIN}:${process.env.PATH}` };
const svgs = readdirSync(`${DIR}/svgframes`).filter(f => f.endsWith('.svg')).sort();
const OUT = `${DIR}/frames`;
rmSync(OUT, { recursive: true, force: true });
mkdirSync(OUT, { recursive: true });
const CONC = +(process.argv[2] || 6);
let next = 0, done = 0;

function worker() {
  return new Promise(resolve => {
    const run = () => {
      if (next >= svgs.length) return resolve();
      const f = svgs[next++];
      const out = `${OUT}/${f.replace('.svg', '.png')}`;
      const p = spawn('rsvg-convert', ['-w', '1080', '-h', '1920', `${DIR}/svgframes/${f}`, '-o', out], { env: ENV, stdio: 'ignore' });
      p.on('exit', () => {
        done++;
        if (done % 50 === 0) console.log(`raster ${done}/${svgs.length}`);
        run();
      });
    };
    run();
  });
}
await Promise.all(Array.from({ length: CONC }, worker));
console.log('raster done');

const enc = spawnSync('ffmpeg', [
  '-y',
  '-framerate', '30',
  '-i', `${OUT}/f_%04d.png`,
  '-i', `${DIR}/audio.wav`,
  '-vf', `noise=alls=7:allf=t+u,format=yuv420p`,
  '-c:v', 'libx264', '-preset', 'medium', '-crf', '19',
  '-profile:v', 'high', '-level', '4.2',
  '-c:a', 'aac', '-b:a', '192k',
  '-ar', '44100', '-shortest',
  '-movflags', '+faststart',
  '-t', '15',
  `${DIR}/instagram-reel.mp4`,
], { env: ENV, encoding: 'utf8' });
console.log(enc.stderr.split('\n').slice(-6).join('\n'));
console.log('ffmpeg exit', enc.status);
