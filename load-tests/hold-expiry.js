// Skenario: hold yang tidak dibayar harus kedaluwarsa dan kursinya bisa dipesan lagi,
// meskipun hold dibuat di satu instance dan dibaca/dipesan ulang lewat instance lain.
// Jalankan stack dengan TTL pendek agar test cepat:
//   $env:BOOKING_HOLD_TTL_SECONDS = "20"; docker compose up -d --build
//   k6 run -e HOLD_TTL=20 load-tests/hold-expiry.js
import { check, sleep } from 'k6';
import { Counter } from 'k6/metrics';
import { auth, getJson, pickShowtime, postJson, registerUsers, upstreamOf } from './lib/common.js';

const TTL = Number(__ENV.HOLD_TTL || 20);
const ROUNDS = Number(__ENV.ROUNDS || 10);
const reheld = new Counter('seats_reheld_after_expiry');
const instancesSeen = new Counter('requests_by_instance');

export const options = {
  setupTimeout: '120s',
  scenarios: {
    kedaluwarsa: { executor: 'per-vu-iterations', vus: ROUNDS, iterations: 1, maxDuration: `${TTL * 3 + 60}s` },
  },
  thresholds: {
    checks: ['rate==1'],
    seats_reheld_after_expiry: [`count==${ROUNDS}`],
  },
};

export function setup() {
  const target = pickShowtime(ROUNDS);
  const tokens = registerUsers(ROUNDS * 2, 'expiry');
  return { showtimeId: target.showtimeId, seatIds: target.seatIds.slice(0, ROUNDS), tokens };
}

export default function (data) {
  const i = __VU - 1;
  const seat = data.seatIds[i];
  const [first, second] = [data.tokens[i * 2], data.tokens[i * 2 + 1]];
  const body = { showtimeId: data.showtimeId, seatIds: [seat] };

  const hold = postJson('/bookings/hold', body, auth(first));
  instancesSeen.add(1, { instance: upstreamOf(hold) });
  check(hold, { 'first hold 201': (r) => r.status === 201 });
  const bookingId = hold.json('data.id');

  const blocked = postJson('/bookings/hold', body, auth(second));
  check(blocked, { 'second user blocked while held (409)': (r) => r.status === 409 });

  sleep(TTL + 2);

  // Kursi harus kembali tersedia (dibaca lewat instance mana pun).
  const map = getJson(`/showtimes/${data.showtimeId}/seats`);
  instancesSeen.add(1, { instance: upstreamOf(map) });
  check(map, {
    'seat AVAILABLE after expiry': (r) => r.json('data.seats').find((s) => s.id === seat).status === 'AVAILABLE',
  });

  const retry = postJson('/bookings/hold', body, auth(second));
  instancesSeen.add(1, { instance: upstreamOf(retry) });
  if (check(retry, { 'second user can hold after expiry (201)': (r) => r.status === 201 })) reheld.add(1);

  // Membayar hold yang sudah kedaluwarsa harus ditolak dengan 410.
  const late = postJson('/payments/simulate', { bookingId, method: 'SIM_VA' }, auth(first));
  check(late, { 'paying an expired hold returns 410': (r) => r.status === 410 });

  // Rapikan: lepaskan hold kedua.
  postJson(`/bookings/${retry.json('data.id')}/cancel`, {}, auth(second));
}
