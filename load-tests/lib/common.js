// Helper bersama untuk skrip k6 CineSeat.
import http from 'k6/http';
import { check, fail } from 'k6';

/** Base URL API. Default: load balancer nginx dari docker compose. */
export const BASE = __ENV.BASE_URL || 'http://localhost:8080/api';

const JSON_HEADERS = { 'Content-Type': 'application/json' };

export function auth(token) {
  return { headers: { ...JSON_HEADERS, Authorization: `Bearer ${token}` } };
}

export function getJson(path, params) {
  return http.get(`${BASE}${path}`, params);
}

export function postJson(path, body, params = { headers: JSON_HEADERS }) {
  return http.post(`${BASE}${path}`, JSON.stringify(body), params);
}

/**
 * Mendaftarkan `n` customer baru (email unik per run) dan mengembalikan token mereka.
 * Dipanggil di `setup()` agar biaya hashing Argon2 tidak masuk ke metrik skenario.
 */
export function registerUsers(n, prefix) {
  const run = `${prefix}-${Date.now()}`;
  const tokens = [];
  for (let i = 0; i < n; i++) {
    const res = postJson('/auth/register', {
      email: `${run}-${i}@load.test`,
      password: 'load-test-password',
      fullName: `Load Tester ${i}`,
    });
    if (res.status !== 201) fail(`register failed (${res.status}): ${res.body}`);
    tokens.push(res.json('data.accessToken'));
  }
  return tokens;
}

/** Jadwal tayang mendatang dengan kursi tersedia terbanyak, plus id kursi yang masih AVAILABLE. */
export function pickShowtime(minSeats) {
  const list = getJson('/showtimes?limit=500');
  check(list, { 'showtimes listed': (r) => r.status === 200 });
  const candidates = list
    .json('data')
    // Hindari jadwal yang mulai < 30 menit lagi agar tidak tutup di tengah test.
    .filter((s) => new Date(s.startsAt).getTime() - Date.now() > 30 * 60 * 1000)
    .sort((a, b) => b.availableSeats - a.availableSeats);
  for (const s of candidates) {
    const map = getJson(`/showtimes/${s.id}/seats`);
    const seats = map
      .json('data.seats')
      .filter((x) => x.status === 'AVAILABLE')
      .map((x) => x.id);
    if (seats.length >= minSeats) return { showtimeId: s.id, seatIds: seats };
  }
  fail(`no showtime with ${minSeats} available seats; reseed with: cargo run --bin seed -- --reset`);
}

/** Nama instance backend yang melayani respons (diset nginx). */
export function upstreamOf(res) {
  return res.headers['X-Upstream'] || res.headers['x-upstream'] || 'unknown';
}
