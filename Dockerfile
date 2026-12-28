FROM ubuntu:24.04 AS base

ENV DEBIAN_FRONTEND=noninteractive
ENV CI=true
ENV MOON_TOOLCHAIN_FORCE_GLOBALS=true
ENV PNPM_HOME="/pnpm"
ENV PATH="/usr/local/bin:$PNPM_HOME/bin:$PNPM_HOME:/root/.cargo/bin:$PATH"
ENV PLAYWRIGHT_BROWSERS_PATH="/ms-playwright"
ENV DX_HOME="/root/.dx"

RUN apt-get update && apt-get install -y --no-install-recommends \
    curl ca-certificates build-essential pkg-config binaryen git \
    && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL https://deb.nodesource.com/setup_24.x | bash - \
    && apt-get install -y --no-install-recommends nodejs \
    && rm -rf /var/lib/apt/lists/*

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y \
    --profile minimal \
    --default-toolchain 1.98.1 \
    --target wasm32-unknown-unknown \
    --component clippy,rustfmt \
    --no-modify-path

RUN set -eux; \
    arch=$(uname -m); \
    case "$arch" in \
      x86_64)  triple="x86_64-unknown-linux-gnu" ;; \
      aarch64) triple="aarch64-unknown-linux-gnu" ;; \
      *) echo "unsupported arch: $arch" >&2; exit 1 ;; \
    esac; \
    curl --retry 5 --retry-delay 2 -fsSL \
      "https://github.com/DioxusLabs/dioxus/releases/download/v0.7.10/dx-${triple}.tar.gz" \
      | tar -xz -C /usr/local/bin

RUN set -eux; \
    arch=$(uname -m); \
    case "$arch" in \
      x86_64)  triple="x86_64-unknown-linux-musl" ;; \
      aarch64) triple="aarch64-unknown-linux-musl" ;; \
      *) echo "unsupported arch: $arch" >&2; exit 1 ;; \
    esac; \
    curl --retry 5 --retry-delay 2 -fsSL \
      "https://github.com/rustwasm/wasm-bindgen/releases/download/0.2.130/wasm-bindgen-0.2.130-${triple}.tar.gz" \
      | tar -xz --strip-components=1 -C /usr/local/bin \
          "wasm-bindgen-0.2.130-${triple}/wasm-bindgen"; \
    mkdir -p "${DX_HOME}/bin"; \
    cp /usr/local/bin/wasm-bindgen "${DX_HOME}/bin/wasm-bindgen"

RUN corepack enable && corepack prepare pnpm@11.13.1 --activate
RUN pnpm add -g @moonrepo/cli@2.6.1 @tailwindcss/cli@4.3.3 @playwright/test@1.61.1

RUN git config --global --add safe.directory '*'

WORKDIR /app

FROM base AS development

COPY .npmrc package.json pnpm-lock.yaml pnpm-workspace.yaml ./
COPY crates/hotkey_editor/presentation/website/e2e/package.json crates/hotkey_editor/presentation/website/e2e/package.json
RUN pnpm install --frozen-lockfile

FROM base AS builder

COPY .npmrc package.json pnpm-lock.yaml pnpm-workspace.yaml ./
COPY crates/hotkey_editor/presentation/website/e2e/package.json crates/hotkey_editor/presentation/website/e2e/package.json
RUN pnpm install --frozen-lockfile

COPY . .
RUN moon run hotkey_editor_presentation_website:dx/bundle

FROM nginx:alpine AS production

COPY --from=builder /app/target/dx/hotkey_editor_website/release/web/public /usr/share/nginx/html/warcraft-hotkey-editor
COPY <<'NGINX_CONF' /etc/nginx/conf.d/default.conf
server {
    listen 80;
    root /usr/share/nginx/html;

    location = / {
        return 301 /warcraft-hotkey-editor/;
    }

    location /warcraft-hotkey-editor/ {
        try_files $uri $uri/ /warcraft-hotkey-editor/index.html;
    }

    location /_dioxus {
        access_log off;
        return 404;
    }
}
NGINX_CONF
EXPOSE 80

FROM base AS e2e

COPY .npmrc package.json pnpm-lock.yaml pnpm-workspace.yaml ./
COPY crates/hotkey_editor/presentation/website/e2e/package.json crates/hotkey_editor/presentation/website/e2e/package.json
RUN pnpm install --frozen-lockfile \
    && playwright install --with-deps chromium firefox webkit \
    && pnpm --filter @warcraft-hotkey-editor/e2e add @playwright/test@1.61.1

COPY --from=builder /app/target/dx/hotkey_editor_website/release/web/public /app/dist/warcraft-hotkey-editor
COPY crates/hotkey_editor/presentation/website/e2e crates/hotkey_editor/presentation/website/e2e

ENV STATIC_DIR=/app/dist

WORKDIR /app/crates/hotkey_editor/presentation/website/e2e
CMD ["/app/crates/hotkey_editor/presentation/website/e2e/node_modules/.bin/playwright", "test"]
