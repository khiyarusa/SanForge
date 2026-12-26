#!/usr/bin/env bash
# Stage 51/57/59: builds the standalone release artifacts (frontend dist,
# release Rust binaries, docs/licenses/changelog, golden RP project) and
# packages them into a portable archive. Unsigned builds are labelled honestly.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
VERSION="${SANFORGE_VERSION_OVERRIDE:-$(node -p "require('./package.json').version")}"
OUT="${1:-release}"
mkdir -p "$OUT"
STAGE="$(mktemp -d "${TMPDIR:-/tmp}/sanforge-release-XXXXXX")"
trap 'rm -rf "$STAGE"' EXIT
echo "== build frontend =="
npm run build >/dev/null
npm run perf-gate
echo "== build rust release bins =="
cargo build --release -p sanforge-server --bins
PKG="$STAGE/sanforge-$VERSION-linux-x64"
mkdir -p "$PKG"/{bin,dist,docs,examples/golden-rp,scripts}
cp -r dist/. "$PKG/dist/"
cp target/release/sanforge-server target/release/sanforge-boot target/release/sanforge-export "$PKG/bin/"
cp README.md CHANGELOG.md "$PKG/"
cp docs/07-tools-versions-licenses.md docs/11-release-packaging.md docs/release-checklist.md docs/security-audit.md docs/release-notes-v1.0.0.md "$PKG/docs/" 2>/dev/null || true
cp crates/core/tests/fixtures/full_rp.json "$PKG/examples/golden-rp/project.json"
cp data/provenance.json "$PKG/docs/provenance.json"
cat > "$PKG/README-FA.md" <<'MD'
# SanForge — بستهٔ قابل حمل لینوکس (x64)

این بستهٔ قابل حمل شامل برنامهٔ وب ساخته‌شده (`dist/`)، هستهٔ سرور محلی (`bin/sanforge-server`)، ابزار تست بوت (`bin/sanforge-boot`) و ابزار خروجی (`bin/sanforge-export`) است.

## اجرا بدون نصب
```bash
cd sanforge-*-linux-x64
./bin/sanforge-server
# مرورگر را روی http://127.0.0.1:4815 باز کن
```
`SANFORGE_DIST=dist` و `SANFORGE_PORT=4815` قابل تغییرن'.

## خروجی و تست بوت
```bash
./bin/sanforge-export --fixture examples/golden-rp/project.json --target openmp --out /tmp/sf-export --zip /tmp/sf-export.zip
# تست بوت واقعی بعد از اجرای scripts/setup_toolchain.sh در مخزن اصلی:
./bin/sanforge-boot --fixture examples/golden-rp/project.json --target openmp
./bin/sanforge-boot --fixture examples/golden-rp/project.json --target classic
```

## نکته‌ها
- هیچ دارایی راک‌استار داخل این بسته نیست؛ نقشهٔ پیش‌فرض از منابع عمومی دارای لایسنس استخراج شده و حالت نقشهٔ واقعی از پوشهٔ GTA خودتان فقط می‌خواند.
- کلید API ایجنت فقط در کی‌چین سیستم سیستم‌عامل ذخیره می‌شود.
- بیلدها امضا نشده‌اند و صادقانه «unsigned» برچسب خورده‌اند تا گواهی امضا توسط امین تهیه شود.
- نصب‌کنندهٔ دسکتاپ Tauri 2 پیکربندی‌شده است (`src-tauri/`)، اما در این محیط بدون WebKit/Tauri bundler ساخته نشده؛ بستهٔ قابل حمل جایگزین آماده است.
MD
echo "$VERSION" > "$PKG/VERSION"
(cd "$PKG" && find . -type f -print0 | sort -z | xargs -0 sha256sum > SHA256SUMS)
TAR="$OUT/sanforge-$VERSION-linux-x64.tar.gz"
tar -C "$STAGE" -czf "$TAR" "sanforge-$VERSION-linux-x64"
sha256sum "$TAR" > "$TAR.sha256"
SIZE=$(stat -c%s "$TAR")
echo "artifact: $TAR ($SIZE bytes)"
if [ "$SIZE" -gt $((60*1024*1024)) ]; then echo "FAIL: artifact exceeds 60MB budget"; exit 1; fi
cat > "$OUT/release-manifest.json" <<JSON
{
  "version": "$VERSION",
  "platform": "linux-x64",
  "signed": false,
  "signing_note_fa": "بیلد امضا نشده؛ تا وقتی امین گواهی امضا نده صادقانه unsigned برچسب می‌خورد.",
  "artifact": "$(basename "$TAR")",
  "size_bytes": $SIZE,
  "sha256": "$(cut -d' ' -f1 "$TAR.sha256")",
  "includes": ["dist web app", "sanforge-server", "sanforge-boot", "sanforge-export", "docs", "golden RP project", "provenance/license notes"],
  "excludes_rockstar_assets": true
}
JSON
cat "$OUT/release-manifest.json"
