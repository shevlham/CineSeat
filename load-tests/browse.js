// Skenario: banyak pengguna menjelajah katalog bersamaan (baca saja).
//   k6 run load-tests/browse.js
// Memverifikasi: aplikasi melayani banyak pengguna simultan dengan latensi rendah,
// dan beban tersebar ke beberapa instance backend.
import { check, group, sleep } from 'k6';
import { Counter } from 'k6/metrics';
import { getJson, upstreamOf } from './lib/common.js';

const byInstance = new Counter('requests_by_instance');

export const options = {
  scenarios: {
    browse: {
      executor: 'ramping-vus',
      stages: [
        { duration: '20s', target: 50 },
        { duration: '60s', target: 100 },
        { duration: '20s', target: 0 },
      ],
    },
  },
  thresholds: {
    http_req_failed: ['rate<0.01'],
    'http_req_duration{endpoint:movies}': ['p(95)<300'],
    'http_req_duration{endpoint:showtimes}': ['p(95)<500'],
    'http_req_duration{endpoint:seatmap}': ['p(95)<500'],
    checks: ['rate>0.99'],
  },
};

export function setup() {
  const movies = getJson('/movies?status=NOW_SHOWING&pageSize=50').json('data');
  return { slugs: movies.map((m) => m.slug), ids: movies.map((m) => m.id) };
}

export default function (data) {
  const i = Math.floor(Math.random() * data.slugs.length);
  group('katalog', () => {
    const list = getJson('/movies?status=NOW_SHOWING', { tags: { endpoint: 'movies' } });
    byInstance.add(1, { instance: upstreamOf(list) });
    check(list, { 'movies 200': (r) => r.status === 200 });
    const detail = getJson(`/movies/slug/${data.slugs[i]}`, { tags: { endpoint: 'movies' } });
    check(detail, { 'movie detail 200': (r) => r.status === 200 });
  });
  sleep(0.5);

  let showtimeId;
  group('jadwal', () => {
    const res = getJson(`/showtimes?movieId=${data.ids[i]}`, { tags: { endpoint: 'showtimes' } });
    byInstance.add(1, { instance: upstreamOf(res) });
    check(res, { 'showtimes 200': (r) => r.status === 200 });
    const list = res.json('data') || [];
    if (list.length) showtimeId = list[Math.floor(Math.random() * list.length)].id;
  });
  sleep(0.5);

  if (showtimeId) {
    group('peta kursi', () => {
      const res = getJson(`/showtimes/${showtimeId}/seats`, { tags: { endpoint: 'seatmap' } });
      byInstance.add(1, { instance: upstreamOf(res) });
      check(res, { 'seat map 200': (r) => r.status === 200 && r.json('data.seats').length > 0 });
    });
  }
  sleep(1);
}
