// Demo skenario 4: beban dari banyak pengguna, lalu tunjukkan bahwa SEMUA VM (termasuk VM ke-3
// hasil scale-out) ikut menerima request. Jalankan dengan --no-connection-reuse agar setiap
// request membuka koneksi baru (Azure Load Balancer membagi per koneksi).
//
//   k6 run --no-connection-reuse -e BASE_URL=http://<dns-lb>/api load-tests/demo-vm3.js
//   k6 run --no-connection-reuse -e BASE_URL=... -e RATE=40 -e DURATION=3m load-tests/demo-vm3.js
import { check, sleep } from 'k6';
import { Counter } from 'k6/metrics';
import { getJson } from './lib/common.js';

const RATE = Number(__ENV.RATE || 30);
const DURATION = __ENV.DURATION || '90s';
const perVm = new Counter('dilayani_vm');

// Nama komputer VM Scale Set berurutan: cineseat000000, cineseat000001, cineseat000002, ...
// Threshold dummy (count>=0) membuat k6 menyimpan hitungan per VM untuk ringkasan.
const VM_NAMES = [0, 1, 2, 3, 4, 5].map((i) => `cineseat00000${i}`);
const thresholds = { http_req_failed: ['rate<0.05'] };
for (const n of VM_NAMES) thresholds[`dilayani_vm{vm:${n}}`] = ['count>=0'];

export const options = {
  thresholds,
  scenarios: {
    pengguna: {
      executor: 'constant-arrival-rate',
      rate: RATE,
      timeUnit: '1s',
      duration: DURATION,
      preAllocatedVUs: 50,
      maxVUs: 200,
      exec: 'pengguna',
    },
    pantau: { executor: 'constant-vus', vus: 1, duration: DURATION, exec: 'pantau' },
  },
};

// Setiap "pengguna" membuka daftar film lalu health; health memberi tahu VM mana yang melayani.
export function pengguna() {
  getJson('/movies?status=NOW_SHOWING', { tags: { endpoint: 'movies' } });
  const res = getJson('/health', { tags: { endpoint: 'health' } });
  const vm = res.status === 200 ? res.json('data.instance') : 'GAGAL';
  perVm.add(1, { vm });
  check(res, { 'health 200': (r) => r.status === 200 });
}

// Setiap 10 detik cetak VM yang aktif menjawab.
export function pantau() {
  const seen = {};
  for (let i = 0; i < 15; i++) {
    const r = getJson('/health', { tags: { endpoint: 'pantau' } });
    if (r.status === 200) {
      const n = r.json('data.instance');
      seen[n] = (seen[n] || 0) + 1;
    }
  }
  const t = new Date().toISOString().substring(11, 19);
  console.log(`[${t} UTC] ${Object.keys(seen).length} VM aktif: ${JSON.stringify(seen)}`);
  sleep(10);
}

export function handleSummary(data) {
  const rows = [];
  let total = 0;
  for (const [key, m] of Object.entries(data.metrics)) {
    const match = key.match(/^dilayani_vm\{vm:(.+)\}$/);
    if (match && m.values.count > 0) {
      rows.push([match[1], m.values.count]);
      total += m.values.count;
    }
  }
  rows.sort((a, b) => a[0].localeCompare(b[0]));
  const dur = data.metrics.http_req_duration.values;
  const failed = data.metrics.http_req_failed.values.rate;
  let out = '\n  ===== PEMBAGIAN REQUEST PER VM =====\n';
  for (const [vm, n] of rows) {
    const pct = ((100 * n) / total).toFixed(1);
    out += `  ${vm.padEnd(16)} ${String(n).padStart(5)} request  ${pct.padStart(5)}%  ${'#'.repeat(Math.round((40 * n) / total))}\n`;
  }
  out += '  ------------------------------------\n';
  out += `  ${rows.length} VM menerima request | total ${total}\n`;
  out += `  error ${(failed * 100).toFixed(2)}% | rata-rata ${dur.avg.toFixed(1)} ms | p95 ${dur['p(95)'].toFixed(1)} ms\n\n`;
  return { stdout: out };
}
