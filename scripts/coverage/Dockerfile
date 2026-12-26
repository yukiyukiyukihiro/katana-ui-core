FROM rust:1.97.1-bookworm

ARG CARGO_LLVM_COV_VERSION=0.9.4

RUN apt-get update \
    && apt-get install --yes --no-install-recommends \
        ca-certificates \
        ffmpeg \
        fonts-noto-cjk \
        fonts-noto-color-emoji \
        libegl1-mesa-dev \
        libwayland-dev \
        libx11-dev \
        libxcursor-dev \
        libxi-dev \
        libxkbcommon-dev \
        libxkbcommon-x11-dev \
        libxrandr-dev \
        mesa-vulkan-drivers \
        pkg-config \
        xauth \
        xfonts-base \
        xvfb \
    && rm -rf /var/lib/apt/lists/*

# 行計測の基準はリリース済みの Rust に固定し、計測 CLI は別に更新する。
RUN rustc --version | grep -F 'rustc 1.97.1 ' \
    && rustup component add llvm-tools-preview \
    && cargo install cargo-llvm-cov --version "=${CARGO_LLVM_COV_VERSION}" --locked

# 実行時に外部へ接続せず、配布側で公開されたアーキテクチャ別のハッシュを照合する。
RUN set -eu; \
    case "$(uname -m)" in \
        aarch64) sum=1fbb6f1e11cd2ffff123b448c45d4b436f79f308a7134a9f1bfb3f1138109007 ;; \
        x86_64) sum=14a7dbbc66390341a5107c442d01e2c79b384d9730eaa5e480c7fbb75133fecb ;; \
        *) exit 0 ;; \
    esac; \
    asset="sccache-v0.23.0-$(uname -m)-unknown-linux-musl"; \
    curl -fsSL --retry 3 "https://github.com/mozilla/sccache/releases/download/v0.23.0/$asset.tar.gz" -o /tmp/cache.tgz; \
    echo "$sum  /tmp/cache.tgz" | sha256sum --check -; \
    tar -xzf /tmp/cache.tgz -C /usr/local/bin --strip-components=1 "$asset/sccache"; \
    rm /tmp/cache.tgz; \
    sccache --version
