// Demo AUTOSCALE OTOMATIS: lonjakan percobaan login.
//
// Setiap login menjalankan verifikasi password Argon2 — sengaja berat di CPU, tetapi hanya
// satu query ringan ke database. Beban ini menaikkan CPU VM (bukan database), sehingga aturan
// autoscale "CPU > 70% selama 5 menit" terpicu dan Azure menambah VM ke-3 sendiri.
// Email yang dipakai tidak terdaftar (domain .invalid), jadi tidak ada akun yang dibuat/diubah.
//
//   k6 run --no-connection-reuse -e BASE_URL=http://<dns-lb>/api load-tests/autoscale-login.js
//   k6 run --no-connection-reuse -e BASE_URL=... -e RATE=100 -e DURATION=15m load-tests/autoscale-login.js
import http from 'k6/http';
import { check, sleep } from 'k6';
import { Counter } from 'k6/metrics';
import { BASE, getJson } from './lib/common.js';

const RATE = Number(__ENV.RATE || 80);
const DURATION = __ENV.DURATION || '15m';
const perVm = new Counter('dilayani_vm');
const VM_NAMES = [0, 1, 2, 3, 4, 5].map((i) => `cineseat00000${i}`);
const thresholds = { 'http_req_duration{endpoint:login}': ['p(95)>=0'] };
for (const n of VM_NAMES) thresholds[`dilayani_vm{vm:${n}}`] = ['count>=0'];

export const options = {
  thresholds,
  scenarios: {
    login: {
      executor: 'constant-arrival-rate',
      rate: RATE,
      timeUnit: '1s',
      duration: DURATION,
      preAllocatedVUs: 100,
      maxVUs: 400,
      exec: 'login',
    },
    pantau: { executor: 'constant-vus', vus: 1, duration: DURATION, exec: 'pantau' },
  },
};

// 401 = jawaban normal untuk password salah; jangan dihitung sebagai kegagalan.
const loginParams = {
  headers: { 'Content-Type': 'application/json' },
  responseCallback: http.expectedStatuses(401),
  tags: { endpoint: 'login' },
};

export function login() {
  const body = JSON.stringify({
    email: `beban-${__VU}-${__ITER}@contoh.invalid`,
    password: 'bukan-password-asli',
  });
  const res = http.post(`${BASE}/auth/login`, body, loginParams);
  check(res, { 'login ditolak (401)': (r) => r.status === 401 });
}

// Setiap 15 detik: VM mana saja yang aktif menjawab.
export function pantau() {
  const seen = {};
  for (let i = 0; i < 15; i++) {
    const r = getJson('/health', { tags: { endpoint: 'pantau' } });
    if (r.status === 200) {
      const n = r.json('data.instance');
      seen[n] = (seen[n] || 0) + 1;
      perVm.add(1, { vm: n });
    }
  }
  const jam = new Date(Date.now() + 7 * 3600 * 1000).toISOString().substring(11, 19);
  const daftar = Object.keys(seen).sort().join(', ');
  console.log(`[${jam} WIB] ${Object.keys(seen).length} VM aktif: ${daftar}  ${JSON.stringify(seen)}`);
  sleep(15);
}

export function handleSummary(data) {
  const rows = [];
  for (const [key, m] of Object.entries(data.metrics)) {
    const match = key.match(/^dilayani_vm\{vm:(.+)\}$/);
    if (match && m.values.count > 0) rows.push([match[1], m.values.count]);
  }
  rows.sort((a, b) => a[0].localeCompare(b[0]));
  const login = data.metrics['http_req_duration{endpoint:login}'];
  let out = '\n  ===== VM YANG TERLIHAT MELAYANI SELAMA UJI =====\n';
  for (const [vm, n] of rows) out += `  ${vm.padEnd(16)} ${String(n).padStart(5)} cek health\n`;
  out += `  ${rows.length} VM terlihat\n`;
  out += `  login per detik: ${RATE} | total request ${data.metrics.http_reqs.values.count}`;
  out += ` | error ${(data.metrics.http_req_failed.values.rate * 100).toFixed(2)}%\n`;
  if (login) out += `  waktu login rata-rata ${login.values.avg.toFixed(0)} ms | p95 ${login.values['p(95)'].toFixed(0)} ms\n`;
  return { stdout: `${out}\n` };
}
