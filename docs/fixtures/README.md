# Golden fixtures generator layout

Setiap `layout-*.json` adalah input `LayoutConfig`, dan `layout-*.expected.json` adalah output
generator kursi (Rust, `backend/src/services/layout_generator.rs`) untuk input tersebut.

- Test Rust `matches_golden_fixtures` gagal jika output berubah.
- Port TypeScript generator (Fase 6, untuk pratinjau editor layout) diuji terhadap file yang
  sama, sehingga pratinjau di browser identik dengan kursi yang disimpan backend.

Jika perubahan algoritma memang disengaja, perbarui file expected dari folder `backend/`:

```powershell
$env:UPDATE_GOLDEN = "1"; cargo test matches_golden_fixtures; Remove-Item Env:UPDATE_GOLDEN
```

Lalu tinjau diff-nya sebelum commit.
