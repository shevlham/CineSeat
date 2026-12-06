import { describe, expect, it } from 'vitest';
import { ApiError, parseResponse } from './api';

const json = (status: number, body: unknown) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });

describe('parseResponse', () => {
  it('membuka format respons sukses', async () => {
    const res = await parseResponse<{ a: number }>(json(200, { data: { a: 1 } }));
    expect(res.data.a).toBe(1);
  });

  it('melempar ApiError dengan kode error dari backend', async () => {
    const err = await parseResponse(
      json(409, { error: { code: 'SEAT_UNAVAILABLE', message: 'taken', details: { seatIds: [3] } } }),
    ).catch((e: unknown) => e);
    expect(err).toBeInstanceOf(ApiError);
    expect((err as ApiError).status).toBe(409);
    expect((err as ApiError).code).toBe('SEAT_UNAVAILABLE');
    expect((err as ApiError).details).toEqual({ seatIds: [3] });
  });

  it('menangani body error non-JSON (mis. proxy 502)', async () => {
    const err = await parseResponse(new Response('Bad Gateway', { status: 502 })).catch(
      (e: unknown) => e,
    );
    expect((err as ApiError).code).toBe('HTTP_ERROR');
  });

  it('menolak body 2xx tanpa field data', async () => {
    await expect(parseResponse(json(200, { nope: true }))).rejects.toMatchObject({
      code: 'BAD_RESPONSE',
    });
  });
});
