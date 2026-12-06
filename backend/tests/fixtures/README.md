# Fixture test

`google-test-key.pem` dan `google-other-key.pem` adalah kunci RSA **khusus test** yang dibuat
untuk integration test login Google (`tests/api_google.rs`). Kunci ini bukan rahasia dan tidak
dipakai di luar test: test menandatangani ID token palsu dengan `google-test-key.pem`, lalu
backend memverifikasinya terhadap `google-test-jwks.json` (kunci publik pasangannya).
`google-other-key.pem` dipakai untuk menguji token dengan tanda tangan yang salah.
