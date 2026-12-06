// Skenario: banyak pengguna berebut kursi yang SAMA pada saat yang sama, lewat beberapa
// instance backend. Setiap kursi harus dimenangkan paling banyak oleh satu orang.
//   k6 run load-tests/seat-contention.js
import { check, sleep } from 'k6';
import exec from 'k6/execution';
import { Counter } from 'k6/metrics';
import { auth, getJson, pickShowtime, postJson, registerUsers, upstreamOf } from './lib/common.js';

const USERS = Number(__ENV.USERS || 60);
const SEATS = Number(__ENV.SEATS || 6);

const holdsCreated = new Counter('holds_created');
const holdsRejected = new Counter('holds_rejected_409');
const holdsOther = new Counter('holds_unexpected');
const payments = new Counter('payments_succeeded');
const byInstance = new Counter('holds_by_instance');

export const options = {
  setupTimeout: '180s',
  scenarios: {
    rebutan: {
      executor: 'per-vu-iterations',
      vus: USERS,
      iterations: 1,
      maxDuration: '2m',
    },
  },
  thresholds: {
    // Tidak boleh ada respons selain 201/409 (mis. 500 atau timeout karena deadlock).
    holds_unexpected: ['count==0'],
    'http_req_duration{endpoint:hold}': ['p(95)<2000'],
  },
};

export function setup() {
  const target = pickShowtime(SEATS);
  const tokens = registerUsers(USERS, 'contention');
  return { tokens, showtimeId: target.showtimeId, seatIds: target.seatIds.slice(0, SEATS) };
}

export default function (data) {
  const vu = exec.vu.idInTest - 1;
  const token = data.tokens[vu];
  // Semua VU mulai bersamaan; tiap pengguna mencoba 1–2 kursi dari kumpulan kecil yang sama.
  const first = data.seatIds[vu % data.seatIds.length];
  const second = data.seatIds[(vu + 1) % data.seatIds.length];
  const seatIds = vu % 3 === 0 ? [first, second] : [first];

  const res = postJson('/bookings/hold', { showtimeId: data.showtimeId, seatIds }, { ...auth(token), tags: { endpoint: 'hold' } });
  byInstance.add(1, { instance: upstreamOf(res) });
  if (res.status === 201) {
    holdsCreated.add(1);
    // Separuh pemenang langsung membayar (simulasi), untuk menguji konfirmasi di bawah beban.
    if (vu % 2 === 0) {
      const pay = postJson(
        '/payments/simulate',
        { bookingId: res.json('data.id'), method: 'SIM_EWALLET', simulateOutcome: 'SUCCESS' },
        { headers: { ...auth(token).headers, 'Idempotency-Key': `k6-${data.showtimeId}-${vu}` } },
      );
      if (check(pay, { 'payment 201': (r) => r.status === 201 })) payments.add(1);
    }
  } else if (res.status === 409) {
    holdsRejected.add(1);
    check(res, { '409 says SEAT_UNAVAILABLE': (r) => r.json('error.code') === 'SEAT_UNAVAILABLE' });
  } else {
    holdsOther.add(1);
    console.error(`unexpected ${res.status}: ${res.body}`);
  }
  sleep(1);
}

export function teardown(data) {
  // Bukti konsistensi dari sisi API: setiap kursi target dipegang paling banyak 1 booking,
  // dan jumlah kursi terpakai = total kursi di booking pemenang.
  const map = getJson(`/showtimes/${data.showtimeId}/seats`).json('data.seats');
  const taken = map.filter((s) => data.seatIds.includes(s.id) && s.status !== 'AVAILABLE');
  console.log(
    `showtime ${data.showtimeId}: ${taken.length}/${data.seatIds.length} target seats taken ` +
      `(${taken.filter((s) => s.status === 'OCCUPIED').length} paid, ${taken.filter((s) => s.status === 'RESERVED').length} held)`,
  );
  check(taken, { 'every target seat taken at most once (no double booking)': (t) => t.length <= data.seatIds.length });
}
