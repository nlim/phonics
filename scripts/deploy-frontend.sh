#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FRONTEND_DIR="$ROOT_DIR/frontend"

cd "$FRONTEND_DIR"

command -v dx >/dev/null || {
  echo "Dioxus CLI is not installed. Install it with:"
  echo "  cargo binstall dioxus-cli --locked"
  exit 1
}

command -v vercel >/dev/null || {
  echo "Vercel CLI is not installed. Install it with:"
  echo "  npm install --global vercel"
  exit 1
}

echo "Building Dioxus frontend..."
dx bundle --web --release

PACKAGE_NAME="$(
  awk -F' *= *' '
    /^\[package\]/ { in_package=1; next }
    /^\[/ { in_package=0 }
    in_package && /^name *=/ {
      gsub(/"/, "", $2)
      print $2
      exit
    }
  ' Cargo.toml
)"

if [[ -z "$PACKAGE_NAME" ]]; then
  echo "Could not determine Cargo package name"
  exit 1
fi

WEB_DIR="$ROOT_DIR/target/dx/$PACKAGE_NAME/release/web"

if [[ -d "$WEB_DIR/public" ]]; then
  STATIC_DIR="$WEB_DIR/public"
else
  STATIC_DIR="$WEB_DIR"
fi

if [[ ! -f "$STATIC_DIR/index.html" ]]; then
  echo "Could not find index.html in $STATIC_DIR"
  find "$WEB_DIR" -maxdepth 2 -type f | head -50
  exit 1
fi

echo "Preparing Vercel static output from:"
echo "  $STATIC_DIR"

rm -rf "$ROOT_DIR/.vercel/output"
mkdir -p "$ROOT_DIR/.vercel/output/static"

cp -R "$STATIC_DIR"/. "$ROOT_DIR/.vercel/output/static/"

cat > "$ROOT_DIR/.vercel/output/config.json" <<'EOF'
{
  "version": 3,
  "routes": [
    { "handle": "filesystem" },
    { "src": "/(.*)", "dest": "/index.html" }
  ]
}
EOF

cd "$ROOT_DIR"

echo "Deploying to Vercel..."
vercel deploy --prebuilt --prod
