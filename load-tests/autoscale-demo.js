// Demo auto-scaling Azure VM Scale Set: beban stabil cukup lama agar rata-rata CPU melewati
// ambang aturan autoscale (mis. > 70% selama 5 menit), lalu VM baru muncul sendiri.
//
//   k6 run -e BASE_URL=http://<dns-load-balancer>/api load-tests/autoscale-demo.js
//   k6 run -e BASE_URL=... -e RATE=300 -e DURATION=20m load-tests/autoscale-demo.js
//
// Skenario `watch` mencetak setiap 10 detik instance mana saja yang menjawab, sehingga VM
// baru terlihat langsung di terminal saat ia mulai menerima traffic dari load balancer.
import { check, sleep } from 'k6';
import { getJson } from './lib/common.js';

const RATE = Number(__ENV.RATE || 150);
const DURATION = __ENV.DURATION || '15m';

export const options = {
  scenarios: {
    beban: {
      executor: 'constant-arrival-rate',
      rate: RATE,
      timeUnit: '1s',
      duration: DURATION,
      preAllocatedVUs: 100,
      maxVUs: 500,
      exec: 'load',
    },
    watch: {
      executor: 'constant-vus',
      vus: 1,
      duration: DURATION,
      exec: 'watch',
    },
  },
};

export function setup() {
  const showtimes = getJson('/showtimes?limit=100').json('data');
  return { ids: showtimes.map((s) => s.id) };
}

// Peta kursi: query terberat yang paling sering dipanggil pengguna.
export function load(data) {
  const id = data.ids[Math.floor(Math.random() * data.ids.length)];
  const res = getJson(`/showtimes/${id}/seats`, { tags: { endpoint: 'seatmap' } });
  check(res, { '200': (r) => r.status === 200 });
}

export function watch() {
  const seen = {};
  for (let i = 0; i < 20; i++) {
    const res = getJson('/health', { tags: { endpoint: 'health' } });
    if (res.status === 200) {
      const name = res.json('data.instance');
      seen[name] = (seen[name] || 0) + 1;
    }
  }
  const t = new Date().toISOString().substring(11, 19);
  console.log(`[${t}] ${Object.keys(seen).length} instance aktif: ${JSON.stringify(seen)}`);
  sleep(10);
}
