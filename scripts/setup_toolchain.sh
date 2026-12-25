#!/usr/bin/env bash
# Downloads pinned test-server toolchains (open.mp primary, SA-MP classic,
# pawncc) into SANFORGE_TOOLCHAIN (default ~/workspace/sanforge-tmp/toolchain)
# and writes env.sh with the paths the Rust boot harness reads.
# Binaries are NOT committed to the repository.
set -euo pipefail

TOOLCHAIN="${SANFORGE_TOOLCHAIN:-$HOME/workspace/sanforge-tmp/toolchain}"
mkdir -p "$TOOLCHAIN"
cd "$TOOLCHAIN"

OMP_URL="https://github.com/openmultiplayer/open.mp/releases/download/v1.6.7.3218/open.mp-linux-x86.tar.gz"
PAWN_URL="https://github.com/pawn-lang/compiler/releases/download/v3.10.10/pawnc-3.10.10-linux.tar.gz"
SAMP_URL="https://raw.githubusercontent.com/zaleegans/SAMP037SVR.TAR.GZ/main/samp037svr_R2-2-1.tar.gz"
SAMP_REPO_URL="https://codeload.github.com/zaleegans/SAMP037SVR.TAR.GZ/tar.gz/refs/heads/main"
SAMP_SHA256="83b274c214aa42331fa147ded69278658816e8f4fdce6f285e3bcd0198e1e596"

fetch() {
  local url="$1" out="$2"
  if [ ! -s "$out" ]; then
    echo "[setup_toolchain] downloading $out"
    curl -fsSL --retry 6 --retry-delay 3 --retry-all-errors -o "$out.part" "$url"
    mv "$out.part" "$out"
  fi
}

fetch "$OMP_URL" omp.tar.gz
fetch "$PAWN_URL" pawncc.tar.gz
if [ ! -s samp037svr_R2-2-1.tar.gz ]; then
  if ! curl -fsSL --retry 3 --retry-delay 2 -o samp037svr_R2-2-1.tar.gz.part "$SAMP_URL"; then
    rm -f samp037svr_R2-2-1.tar.gz.part
    echo "[setup_toolchain] direct classic archive failed, fetching repo archive"
    fetch "$SAMP_REPO_URL" samp-repo.tar.gz
    mkdir -p samp-repo-extract
    tar xzf samp-repo.tar.gz -C samp-repo-extract --strip-components=1 SAMP037SVR.TAR.GZ-main/samp037svr_R2-2-1.tar.gz
    mv samp-repo-extract/samp037svr_R2-2-1.tar.gz samp037svr_R2-2-1.tar.gz
    rm -rf samp-repo-extract samp-repo.tar.gz
  else
    mv samp037svr_R2-2-1.tar.gz.part samp037svr_R2-2-1.tar.gz
  fi
fi

if [ ! -x Server/omp-server ]; then
  mkdir -p Server
  tar xzf omp.tar.gz -C .
fi
if [ ! -x pawnc-3.10.10-linux/bin/pawncc ]; then
  tar xzf pawncc.tar.gz
fi
if [ ! -x samp-classic/samp03/samp03svr ]; then
  echo "$SAMP_SHA256  samp037svr_R2-2-1.tar.gz" | sha256sum -c -
  mkdir -p samp-classic
  tar xzf samp037svr_R2-2-1.tar.gz -C samp-classic
fi

# 32-bit runtime info for CI: either run directly (with i386 libs) or set
# SANFORGE_RUNNER=/usr/bin/qemu-i386 SANFORGE_RUNNER_SYSROOT=/ before calling.
cat > "$TOOLCHAIN/env.sh" <<EOF
export SANFORGE_TOOLCHAIN="$TOOLCHAIN"
export SANFORGE_PAWNCC="$TOOLCHAIN/pawnc-3.10.10-linux/bin/pawncc"
export SANFORGE_PAWNCC_LIB="$TOOLCHAIN/pawnc-3.10.10-linux/lib"
export SANFORGE_OMP_DIR="$TOOLCHAIN/Server"
export SANFORGE_CLASSIC_DIR="$TOOLCHAIN/samp-classic/samp03"
EOF

echo "[setup_toolchain] ready at $TOOLCHAIN"
cat "$TOOLCHAIN/env.sh"
