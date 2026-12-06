// Stress test: menaikkan laju request (tanpa jeda berpikir) untuk mencari batas kapasitas
// stack saat ini (2 instance API + 1 MySQL di satu mesin).
//   k6 run load-tests/stress.js
//   k6 run -e PEAK=3000 load-tests/stress.js
import { check } from 'k6';
import { getJson } from './lib/common.js';

const PEAK = Number(__ENV.PEAK || 1500);

export const options = {
  scenarios: {
    naik: {
      executor: 'ramping-arrival-rate',
      startRate: 100,
      timeUnit: '1s',
      preAllocatedVUs: 200,
      maxVUs: 1000,
      stages: [
        { duration: '20s', target: Math.round(PEAK / 2) },
        { duration: '30s', target: PEAK },
        { duration: '20s', target: PEAK },
      ],
    },
  },
  thresholds: {
    http_req_failed: ['rate<0.01'],
    http_req_duration: ['p(95)<500'],
  },
};

export function setup() {
  const showtimes = getJson('/showtimes?limit=100').json('data');
  return { ids: showtimes.map((s) => s.id) };
}

export default function (data) {
  // Campuran: 50% peta kursi (query terberat yang sering dipanggil), 30% daftar jadwal, 20% film.
  const r = Math.random();
  let res;
  if (r < 0.5) {
    res = getJson(`/showtimes/${data.ids[Math.floor(Math.random() * data.ids.length)]}/seats`, { tags: { endpoint: 'seatmap' } });
  } else if (r < 0.8) {
    res = getJson('/showtimes?city=Jakarta', { tags: { endpoint: 'showtimes' } });
  } else {
    res = getJson('/movies?status=NOW_SHOWING', { tags: { endpoint: 'movies' } });
  }
  check(res, { '200': (x) => x.status === 200 });
}
