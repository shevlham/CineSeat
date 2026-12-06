-- Pemeriksaan konsistensi data booking setelah load test.
-- Setiap baris "violations" HARUS bernilai 0.
--   docker compose exec -T mysql mysql -u cineseat -pcineseat cineseat < load-tests/verify-consistency.sql

SELECT 'kursi dipesan ganda (showtime, seat)' AS pemeriksaan, COUNT(*) AS violations
FROM (SELECT showtime_id, seat_id FROM booking_seats GROUP BY showtime_id, seat_id HAVING COUNT(*) > 1) x
UNION ALL
SELECT 'booking_seats milik booking CANCELLED/EXPIRED', COUNT(*)
FROM booking_seats bs JOIN bookings b ON b.id = bs.booking_id
WHERE b.status IN ('CANCELLED', 'EXPIRED')
UNION ALL
SELECT 'booking aktif dengan jumlah kursi tidak cocok', COUNT(*)
FROM bookings b
WHERE b.status IN ('HELD', 'CONFIRMED')
  AND b.seat_count <> (SELECT COUNT(*) FROM booking_seats bs WHERE bs.booking_id = b.id)
UNION ALL
SELECT 'total booking <> jumlah harga kursi', COUNT(*)
FROM bookings b
WHERE b.status IN ('HELD', 'CONFIRMED')
  AND b.total_amount <> (SELECT COALESCE(SUM(bs.price), 0) FROM booking_seats bs WHERE bs.booking_id = b.id)
UNION ALL
SELECT 'booking CONFIRMED tanpa pembayaran SUCCEEDED', COUNT(*)
FROM bookings b
WHERE b.status = 'CONFIRMED'
  AND NOT EXISTS (SELECT 1 FROM payments p WHERE p.booking_id = b.id AND p.status = 'SUCCEEDED')
UNION ALL
SELECT 'booking dengan > 1 pembayaran SUCCEEDED (tagihan ganda)', COUNT(*)
FROM (SELECT booking_id FROM payments WHERE status = 'SUCCEEDED' GROUP BY booking_id HAVING COUNT(*) > 1) x
UNION ALL
SELECT 'booking CONFIRMED dengan jumlah tiket tidak cocok', COUNT(*)
FROM bookings b
WHERE b.status = 'CONFIRMED'
  AND b.seat_count <> (SELECT COUNT(*) FROM tickets t WHERE t.booking_id = b.id)
UNION ALL
SELECT 'tiket VALID pada booking yang tidak CONFIRMED', COUNT(*)
FROM tickets t JOIN bookings b ON b.id = t.booking_id
WHERE t.status = 'VALID' AND b.status <> 'CONFIRMED';

-- Informasi (bukan pelanggaran): hold kedaluwarsa yang belum disapu sweeper.
SELECT 'info: hold kedaluwarsa belum disapu' AS info, COUNT(*) AS jumlah
FROM bookings WHERE status = 'HELD' AND expires_at <= UTC_TIMESTAMP(3);
