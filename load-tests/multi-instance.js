// Skenario: membuktikan backend berjalan sebagai beberapa instance identik di belakang LB,
// dan data tetap konsisten walau request berturut-turut dilayani instance berbeda.
//   k6 run load-tests/multi-instance.js
import { check } from 'k6';
import { Counter } from 'k6/metrics';
import { auth, getJson, pickShowtime, postJson, registerUsers, upstreamOf } from './lib/common.js';

const byInstance = new Counter('health_by_instance');

export const options = {
  setupTimeout: '60s',
  scenarios: { lb: { executor: 'shared-iterations', vus: 10, iterations: 200, maxDuration: '1m' } },
  thresholds: { checks: ['rate==1'], http_req_failed: ['rate==0'] },
};

export function setup() {
  return { token: registerUsers(1, 'multi')[0], target: pickShowtime(1) };
}

export default function () {
  const res = getJson('/health');
  byInstance.add(1, { instance: res.json('data.instance') });
  check(res, { 'health ok + db up': (r) => r.status === 200 && r.json('data.database') === 'up' });
}

export function teardown(data) {
  // Hitung instance yang terlihat dari 50 permintaan health berurutan.
  const seen = {};
  for (let i = 0; i < 50; i++) {
    const r = getJson('/health');
    seen[r.json('data.instance')] = (seen[r.json('data.instance')] || 0) + 1;
  }
  console.log(`instances seen: ${JSON.stringify(seen)}`);
  check(seen, { 'requests spread over >= 2 instances': (s) => Object.keys(s).length >= 2 });

  // Hold di satu instance, lalu baca & batalkan lewat permintaan berikutnya (instance lain).
  const hold = postJson('/bookings/hold', { showtimeId: data.target.showtimeId, seatIds: [data.target.seatIds[0]] }, auth(data.token));
  const id = hold.json('data.id');
  const reads = [];
  for (let i = 0; i < 4; i++) {
    const r = getJson(`/bookings/${id}`, auth(data.token));
    reads.push({ instance: upstreamOf(r), status: r.json('data.status') });
  }
  console.log(`hold created on ${upstreamOf(hold)}; reads: ${JSON.stringify(reads)}`);
  check(reads, { 'every instance sees the same HELD booking': (r) => r.every((x) => x.status === 'HELD') });
  const cancel = postJson(`/bookings/${id}/cancel`, {}, auth(data.token));
  check(cancel, { 'cancel via another instance ok': (r) => r.status === 200 && r.json('data.status') === 'CANCELLED' });
}
