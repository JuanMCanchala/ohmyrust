<p align="center">
  <img src="docs/logo.png" alt="ohmyrust" width="280">
</p>

<p align="center">
  <strong><code>clippy</code> alternatifi değil — 10ms derlemesiz AI ajan koruma duvarı, anti-cheat denetçisi ve TCB makbuz katmanı.</strong><br>
  Kodlama ajanlarının çakışan wrapper'lar yığmasını, <code>./target</code> dizinini şişirmesini, borrow checker'ı <code>.clone()</code> ile aşmaya çalışmasını veya üretim koduna <code>.unwrap()</code> sızdırmasını durdurun.<br>
  <a href="https://agnogad.github.io/ohmyrust/"><strong>Canlı Dokümanlar →</strong></a> ·
  <a href="#kurulum"><strong>Kurulum</strong></a> ·
  <a href="#araç-matrisi"><strong>Araç Matrisi</strong></a> ·
  <a href="#bağımsız-cli-araçları-ai-gerektirmez"><strong>CLI Araçları</strong></a> ·
  <a href="#temel-kurallar"><strong>Temel Kurallar</strong></a> ·
  <a href="#depo-yapısı"><strong>Yapı</strong></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/deps-0-161614" alt="Sıfır bağımlılık">
  <img src="https://img.shields.io/badge/pure-Rust-d9532f" alt="Saf Rust">
  <img src="https://img.shields.io/badge/audit%20rules-25-161614" alt="25 denetim kuralı">
  <img src="https://img.shields.io/badge/references-7-d9532f" alt="7 referans rehberi">
  <img src="https://img.shields.io/badge/agents-6%20supported-161614" alt="6 ajan desteği">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-d9532f" alt="MIT lisansı"></a>
  <img src="https://img.shields.io/badge/Made%20in-T%C3%BCrkiye%20%F0%9F%87%B9%F0%9F%87%B7-E30A17" alt="Made in Türkiye">
</p>

<p align="center">
  <strong>Diller:</strong>
  <a href="README.md">English</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.zh-CN.md">中文</a>
</p>

---

## Neden `ohmyrust`?

AI kodlama ajanları derlenen Rust kodu yazabilir; ancak yavaş yeniden derlemeler, çakışan `RUSTC_WRAPPER` ayarları, `tokio` yürütücü kilitlenmeleri ve kırılgan `.unwrap()` panikleri yüzünden bağlam ve disk harcar. `ohmyrust`, tek bir sıfır bağımlılıklı Rust ikili dosyasında deterministik **audit → scaffold → build → gate** döngüsü sunar:

| Hata Modu (`ohmyrust` Olmadan) | Koruma (`ohmyrust` İle) |
|---|---|
| `kache`, `sccache` ve `cargo-steward` araçlarını aynı anda `RUSTC_WRAPPER` olarak yığmak | `ohmyrust doctor` wrapper çakışmalarını baştan yakalar ve `2` koduyla çıkar |
| Otonom ajan commit'leri boyunca `./target` dizininin onlarca GB'a şişmesi | `cargo-gc` (tek worktree) veya `cargo-steward` (çoklu worktree) kullanımını zorunlu kılar |
| `.unwrap()`, `bool` bayrakları, sessiz `as` dönüşümleri, `.await` boyunca tutulan `std::sync::Mutex` | `ohmyrust init` ile `BeautifulRust` seviyesinde `clippy.toml` + `[lints]` + `deny.toml` üretir |
| Ajanın `fmt`, `clippy` veya eksik araçları atlayıp "testler geçti" demesi | `ohmyrust gate` tüm kapıları çalıştırır ve eksik araçları açıkça `degraded` işaretler |
| Tüm uygulamayı körü körüne Rust'a yeniden yazmak veya GUI/async crate tahmini yapmak | `fast-anything` / `rust-anything`, `crate-stack.md` ve `anomalyco/rune` rehberlerine yönlendirir |

---

## Araç Matrisi

`ohmyrust`, modern Rust AI-agent ekosistemini **5 çakışmasız katmanda** düzenler:

| Katman | Araçlar ve Repolar | Rol | Rehber |
|---|---|---|---|
| **1. Derleme Önbelleği ve `./target` Hijyeni** | [`kunobi-ninja/kache`](https://github.com/kunobi-ninja/kache) · [`0xdoublesharp/cargo-steward`](https://github.com/0xdoublesharp/cargo-steward) · [`leostera/cargo-gc`](https://github.com/leostera/cargo-gc) · [`Swatinem/rust-cache`](https://github.com/Swatinem/rust-cache) · `mold` / `lld` | İçerik adresli önbellek, çoklu worktree CoW sıcak başlangıç, `./target` sıkıştırma, CI önbelleği, hızlı bağlayıcı | [`build-and-cache.md`](skills/ohmyrust/references/build-and-cache.md) |
| **2. Hızlı İç Döngü ve Test** | [`indexable-inc/blaze`](https://github.com/indexable-inc/blaze) (eski `ra-jit`) · [`makepad/relax`](https://github.com/makepad/relax) · `rustc_codegen_cranelift` · `bacon` · `cargo-nextest` · `cargo-llvm-cov` · `cargo-mutants` · `cargo-hakari` | MIR/JIT artımlı derlemeler, canlı hot-patch, Cranelift dev codegen, izole testler, kapsama ve mutasyon geri bildirimi | [`fast-iteration.md`](skills/ohmyrust/references/fast-iteration.md) |
| **3. İdiyomatik Rust, Tuzaklar ve Lint'ler** | [`morganlinton/BeautifulRust`](https://github.com/morganlinton/BeautifulRust) · `cargo-deny` · `cargo-audit` · `cargo-machete` · `miri` | `max-fn-params-bools = 0`, üretimde `.unwrap()` yasağı, `// SAFETY:` ve `reason = "..."`, `await_holding_lock = "deny"`, UB ve tedarik zinciri kontrolleri | [`idiomatic-and-lints.md`](skills/ohmyrust/references/idiomatic-and-lints.md) · [`agent-pitfalls.md`](skills/ohmyrust/references/agent-pitfalls.md) |
| **4. Rust'a Port Etme** | [`EL4CTEO/fast-anything`](https://github.com/EL4CTEO/fast-anything) · [`erkamyaman/rust-anything`](https://github.com/erkamyaman/rust-anything) | Yavaş %5'lik sıcak yolu profille ve yeniden yaz (`fast-anything`) veya modülleri parça parça parite testleriyle taşı (`rust-anything`) | [`porting-to-rust.md`](skills/ohmyrust/references/porting-to-rust.md) |
| **5. Crate Yığını, Şablonlar ve GPU GUI** | `thiserror` / `anyhow` · `tokio` · `clap` · `serde` · `axum` · `reqwest` · `tracing` · `blake3` · `rayon` · [`anomalyco/rune`](https://github.com/anomalyco/rune) | Rüştünü ispatlamış ekosistem varsayılanları, başlangıç şablonları ve headless-first GPU GUI (`rune-kit`, `gpui`, `iced`, `egui`) | [`crate-stack.md`](skills/ohmyrust/references/crate-stack.md) · [`project-templates.md`](skills/ohmyrust/references/project-templates.md) |

---

## Kurulum

Saf Rust (`edition = "2024"`). Sıfır harici crate bağımlılığı.

```bash
cargo binstall ohmyrust   # hazır binary (hızlı)
# veya: cargo install ohmyrust
ohmyrust install --mcp
```

Veya herhangi bir CI akışında **GitHub Action** olarak kullanın:

```yaml
- uses: agnogad/ohmyrust@v0.4.1
  with:
    strict: "true"
    receipt: "true"
```

Veya GitHub / yerel kaynaktan kurun:

```bash
cargo install --git https://github.com/agnogad/ohmyrust
# veya: cargo install --path .
```

Kurucu, `skills/ohmyrust/` paketinin tamamını ikili dosyanın içine gömer, makinenizdeki kodlama ajanlarını algılar ve beceriyi her birine yazar:

| Ajan | Global Kurulum Yolu |
|---|---|
| **Claude Code** | `~/.claude/skills/ohmyrust` |
| **Codex CLI** | `~/.codex/skills/ohmyrust` |
| **Google Antigravity / Gemini CLI** | `~/.gemini/skills/ohmyrust` |
| **Cursor** | `~/.cursor/skills/ohmyrust` |
| **OpenCode** | `~/.config/opencode/skills/ohmyrust` |
| **Paylaşılan `.agents`** | `~/.agents/skills/ohmyrust` |

```bash
ohmyrust install --mcp                 # becerileri kur + tüm harness'lar için MCP yapılandır
ohmyrust mcp install                   # yalnızca MCP yapılandır (claude, codex, gemini, antigravity, cursor, opencode)
ohmyrust mcp install --all             # desteklenen tüm harness'lar için MCP yapılandır
ohmyrust install --target claude       # belirli bir ajan için kur
ohmyrust install --project /path/repo  # <repo>/.agents/skills/ohmyrust içine kur
ohmyrust install --all                 # tüm ajan dizinlerine kur
```

---

## Bağımsız CLI Araçları (AI Gerektirmez)

`ohmyrust` içindeki her alt komut `--json` destekler ve `0` (temiz) veya `2` (engelleyici sorun / hata) çıkış kodu döner.

### 1. `new` — Lint-Temiz Rust Projesi Başlat

```bash
ohmyrust new cli my-app --cwd /path/to/parent --json
```

`cli`, `lib`, `service`, `workspace`, `rune-gui`, `gpui`, `iced` veya `egui` şablonlarını `Cargo.toml`, `src/`, `clippy.toml`, `deny.toml`, `justfile` ve `.ohmyrust/project.json` ile hazırlar.

### 2. `doctor` — Araç Zinciri ve Çakışmaları Denetle

```bash
ohmyrust doctor --json --cwd /path/to/rust-project
```

`rustc`, `cargo`, `rustfmt`, `clippy`, kurulu ekosistem araçlarını, `RUSTC_WRAPPER` çakışmalarını, edition bilgisini ve proje yapılandırma dosyalarını denetler.

### 3. `init` — Lint, `deny.toml`, `justfile`, CI ve Bağlayıcı Kur

```bash
ohmyrust init --cwd /path/to/rust-project --dry-run
ohmyrust init --cwd /path/to/rust-project --apply --linker mold --ci github
```

[`clippy.toml`](skills/ohmyrust/assets/clippy.toml), [`deny.toml`](skills/ohmyrust/assets/deny.toml), [`justfile`](skills/ohmyrust/assets/justfile), `Cargo.toml` içine `[lints]` / `[workspace.lints]` ([`lints.toml`](skills/ohmyrust/assets/lints.toml)), isteğe bağlı `.github/workflows/ci.yml` ([`ci.yml`](skills/ohmyrust/assets/ci.yml)), `.cargo/config.toml` (`mold` veya `lld`) ve `.ohmyrust/project.json` ekler.

### 4. `audit`, `waive` ve `fix` — Sıfır Derlemeli 25 Kurallı Statik Tarama ve Otomatik Düzeltme

```bash
ohmyrust audit --cwd /path/to/rust-project --exclude generated --json
ohmyrust audit --format sarif > results.sarif
ohmyrust audit --format github --min-score 80
ohmyrust audit --rule PROD_UNWRAP,MUTEX_ACROSS_AWAIT --strict
ohmyrust audit --list-rules --json
ohmyrust waive PRINTLN_IN_LIB --reason "CLI-facing library helper" --file src/lib.rs
ohmyrust fix --cwd /path/to/rust-project --apply --resolve-wrapper kache --pin-git
```

`.rs` dosyalarını ve `Cargo.toml` dosyalarını milisaniyeler içinde `PROD_UNWRAP`, `PROD_PANIC_MACRO`, `UNDOCUMENTED_UNSAFE`, `ALLOW_WITHOUT_REASON`, `DBG_OR_TODO`, `RAW_BOOL_PARAM`, `BOX_DYN_ERROR_API`, `BLOCKING_IN_ASYNC_FILE`, `SILENT_ERROR_DROP`, `CLONE_DENSITY`, `UNPINNED_GIT_DEP`, `TOKIO_FULL_IN_LIB`, `MUTEX_ACROSS_AWAIT`, `WILDCARD_DEP_VERSION`, `PRINTLN_IN_LIB`, `LARGE_FILE_LOC`, `TRANSMUTE_USAGE` ve `HARDCODED_SECRET` kuralları için tarar ve `0–100` puan döner.

### 5. `port` — Rust Dışı Repoları Taşıma İçin Analiz Et

```bash
ohmyrust port --cwd /path/to/repo --json
```

Dosya ve satır sayılarını dillere göre sayar, FFI/WASM köprülerini (`pyo3`, `maturin`, `napi`, `wasm-bindgen`, `cxx`) algılar ve `fast-anything` vs `rust-anything` önerisi sunar.

### 6. `clean` — `./target` Boyutunu Ölç ve Sıkıştır

```bash
ohmyrust clean --cwd /path/to/rust-project --apply --min-mb 500 --json
```

`./target` disk kullanımını ölçer ve `cargo-gc` veya `cargo-steward` ile eski derleme çıktılarını temizler.

### 7. `gate` ve `inspect` — Doğrulama Kapısı ve TCB Makbuzu

```bash
ohmyrust gate --cwd /path/to/rust-project --strict --fail-fast --receipt --json
ohmyrust gate --skip deny,machete --verify-unsafe
ohmyrust inspect .ohmyrust/receipt.json --json
ohmyrust inspect --diff base-receipt.json head-receipt.json --json
```

`audit`, `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo nextest run` + `cargo test --doc` (veya `cargo test`), `cargo deny check` ve `cargo machete` adımlarını çalıştırır; her adım için `pass`, `fail` veya `degraded` raporlar.

### 8. `deps`, `timings` ve `mcp` — Kilit Dosyası Tekrarları, Derleme Darboğazları ve MCP Sunucusu

```bash
ohmyrust deps --cwd /path/to/rust-project --json
ohmyrust timings --cwd /path/to/rust-project --run --json
ohmyrust mcp
```

- `deps`: `Cargo.lock` içinde aynı crate'in birden fazla sürümünü bulur.
- `timings`: `cargo build --timings` HTML çıktısını ayrıştırarak en yavaş derlenen crate'leri toplar ve listeler.
- `mcp`: 12 aracı (`ohmyrust_doctor`, `ohmyrust_init`, `ohmyrust_audit`, `ohmyrust_waive`, `ohmyrust_fix`, `ohmyrust_gate`, `ohmyrust_inspect`, `ohmyrust_deps`, `ohmyrust_timings`, `ohmyrust_port`, `ohmyrust_clean`, `ohmyrust_new`) sunan sıfır bağımlılıklı stdio JSON-RPC 2.0 MCP sunucusunu çalıştırır.

---

## Temel Kurallar

1. **Yalnızca tek `RUSTC_WRAPPER`:** Aynı Cargo yapılandırmasında `kache`, `sccache` ve `cargo-steward` araçlarını asla üst üste yığmayın.
2. **Sınırlı `./target`:** Uzun ajan derleme döngülerini `cargo gc` veya `cargo steward` ile sarmalayın.
3. **Üretimde panik yok:** `.unwrap()` / `.expect()` yalnızca `#[cfg(test)]` içinde serbesttir.
4. **Açık `unsafe` ve susturma:** Her `unsafe` bloğu `// SAFETY:`; her `#[allow(...)]` özniteliği `reason = "..."` gerektirir.
5. **Dürüst doğrulama:** Eksik araçlar `degraded` olarak raporlanır; asla sessizce geçmiş sayılmaz.

---

## Depo Yapısı

```text
ohmyrust/
├── Cargo.toml               # BeautifulRust lint'li sıfır bağımlılıklı Rust crate'i
├── clippy.toml              # max-fn-params-bools = 0, test muafiyetleri
├── deny.toml                # Tedarik zinciri ve lisans politikası
├── justfile                 # Standart görev çalıştırıcısı
├── src/                     # Saf Rust CLI ve kütüphane modülleri
├── tests/integration.rs     # Rust entegrasyon test paketi
├── docs/                    # GitHub Pages sitesi ve logo.png
└── skills/ohmyrust/
    ├── SKILL.md             # Tier-2 temel talimatlar ve karar yönlendiricisi
    ├── agents/openai.yaml   # Codex uyumluluk metaverisi
    ├── assets/              # clippy.toml, lints.toml, deny.toml, justfile, ci.yml
    └── references/          # Tier-3 derin rehberler (7 dosya)
```

## Testler

```bash
cargo test
```

---

## Benchmark'lar

Linux üzerinde `ohmyrust` (`v0.4.0`, warm `rustc` cache) ile ölçülen gerçek değerler:

### 1. Sıfır Derlemeli Statik Tarama Ölçeklenmesi

| Kod Tabanı | Dosya | Taranan Satır | `ohmyrust audit` Süresi | Hız |
|---|---:|---:|---:|---:|
| `ohmyrust` | 27 | 10.763 | **10.7 ms** | ~1.01M satır/sn |
| `google/anneal` (`cargo-anneal` crate) | 15 | 31.265 | **51.0 ms** | ~613K satır/sn |
| `google/anneal` (tam workspace) | 1.056 | 667.964 | **368.6 ms** | ~1.81M satır/sn |

### 2. Skillsiz vs. `ohmyrust` ile (AI-Üretimi Rust Hata Korpusu)

Derlemeden geçen ama tipik AI ajan hataları içeren (`#![allow(clippy::all)]`, hardcoded `ghp_...` token, `bool` parametre, `async fn` içinde `std::sync::Mutex`, `reason="fix"` inline waiver, `.unwrap()`, `let _ = std::fs::write(...)`, zayıf `// SAFETY: ok`, `overflow-checks = false`) bir projede:

| Metrik | Skillsiz (`cargo check` + varsayılan `clippy`) | `ohmyrust` ile (`audit` + `gate --receipt`) |
|---|---|---|
| **Exit Code** | `0` (sessizce geçer) | `2` (bloklar) |
| **Süre** | `290.8 ms` (`check`) / `242.8 ms` (`clippy`) | **2.1 ms** (`audit`) |
| **Yakalanan Sorun** | **0 / 11** | **11 / 11** (6 error, 5 warning, skor `0/100`) |
| **TCB Makbuzu** | Yok | `receipt.tainted = true` |

Genişletilmiş 19 kurallı korpusta (`transmute`, `Box<dyn Error>`, `openssl-sys`, pinsiz `git` dep, `"*"` sürüm, `lib.rs` içinde `println!`, `panic!`, `dbg!`) `ohmyrust audit` **19 / 19** kural kategorisini **2.2 ms** içinde yakaladı.

### 3. Araç Zinciri ve Makbuz Süreleri

| İşlem | Süre | Not |
|---|---:|---|
| `ohmyrust inspect --diff` | **2.4 ms** | İki makbuz arası varsayım/taint regresyonu yakalar |
| `ohmyrust doctor --json` | **1,008.2 ms** | 31 Rust/ekosistem aracını paralel tarar |
| `cargo test --quiet` (warm) | **1,807.8 ms** | Tüm unit + entegrasyon test paketi |

---

## Yıldız Geçmişi

<a href="https://www.star-history.com/#agnogad/ohmyrust&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=agnogad/ohmyrust&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=agnogad/ohmyrust&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=agnogad/ohmyrust&type=Date" />
  </picture>
</a>
