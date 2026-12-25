// Shared helpers for headless browser QA scripts (screenshots, perf smoke).
import { spawn } from 'node:child_process';
import { existsSync, readdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';

export function findChrome() {
  const candidates = [
    process.env.CHROME_PATH,
    '/usr/bin/google-chrome',
    '/usr/bin/google-chrome-stable',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
  ].filter(Boolean);
  const cacheRoots = [
    join(homedir(), '.cache', 'ms-playwright'),
    join(process.env.PLAYWRIGHT_BROWSERS_PATH || '/nonexistent'),
  ];
  for (const cache of cacheRoots) {
    if (!existsSync(cache)) continue;
    for (const dir of readdirSync(cache)) {
      if (dir.startsWith('chromium-')) {
        candidates.push(join(cache, dir, 'chrome-linux64', 'chrome'));
        candidates.push(join(cache, dir, 'chrome-linux', 'chrome'));
      }
    }
  }
  candidates.push('/opt/meta-chromium/chrome');
  const found = candidates.find((p) => existsSync(p));
  if (!found) throw new Error('No Chromium/Chrome found. Set CHROME_PATH or install Chrome.');
  return found;
}

export const CHROME_ARGS = [
  '--no-sandbox',
  '--use-gl=angle',
  '--use-angle=swiftshader',
  '--enable-unsafe-swiftshader',
  '--ignore-gpu-blocklist',
  '--disable-dev-shm-usage',
];

export async function ensureServer() {
  const external = process.env.SANFORGE_URL;
  const port = Number(process.env.SANFORGE_PORT || 4815);
  const url = external || `http://127.0.0.1:${port}`;
  if (external) return { url, stop: async () => {} };
  try {
    const res = await fetch(`${url}/api/health`);
    if (res.ok) return { url, stop: async () => {} };
  } catch {
    // not running yet
  }
  const bin = join(process.cwd(), 'target', 'release', 'sanforge-server');
  if (!existsSync(bin)) throw new Error(`Missing ${bin}; run cargo build --release --bin sanforge-server`);
  const child = spawn(bin, [], {
    env: { ...process.env, SANFORGE_DIST: join(process.cwd(), 'dist'), SANFORGE_PORT: String(port) },
    stdio: 'ignore',
  });
  const deadline = Date.now() + 15000;
  while (Date.now() < deadline) {
    try {
      const res = await fetch(`${url}/api/health`);
      if (res.ok) {
        return {
          url,
          stop: async () => {
            child.kill('SIGTERM');
          },
        };
      }
    } catch {
      // retry
    }
    await new Promise((r) => setTimeout(r, 150));
  }
  child.kill('SIGTERM');
  throw new Error('sanforge-server did not become healthy');
}
