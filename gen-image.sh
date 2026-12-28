#!/system/bin/sh
# gen-image.sh — Image generation for OpenCode on Android
#
# Two modes:
#   1. If POLLINATIONS_API_KEY is set → uses Pollinations OpenAI-compatible API
#      with FLUX.1-schnell (high quality, 1024x1024).
#   2. If no key → falls back to Pollinations' no-key GET endpoint (lower quality).
#
# Usage:
#   ./gen-image.sh "a prompt" [out.png] [width] [height]
#
# Examples:
#   export POLLINATIONS_API_KEY=sk_...
#   ./gen-image.sh "a futuristic android city" out.png 1024 1024

set -eu

PROMPT="${1:-a beautiful android in a neon city}"
OUT="${2:-/data/user/0/com.oc.ide/files/usr/tmp/opencode/gen-image.png}"
WIDTH="${3:-1024}"
HEIGHT="${4:-1024}"

ENCODED_PROMPT=$(printf '%s' "$PROMPT" | sed 's/ /%20/g')
API_KEY="${POLLINATIONS_API_KEY:-}"

mkdir -p "$(dirname "$OUT")"

if [ -n "$API_KEY" ]; then
  # Keyed mode: Pollinations OpenAI-compatible images/generations (FLUX)
  echo "[gen-image] Mode: keyed (FLUX.1-schnell via Pollinations API)"
  echo "[gen-image] Prompt: $PROMPT"
  echo "[gen-image] Size: ${WIDTH}x${HEIGHT}"
  echo "[gen-image] Output: $OUT"

  RESPONSE_FILE="/data/user/0/com.oc.ide/files/usr/tmp/opencode/gen-image-response.json"
  curl -fsS --max-time 180 -X POST "https://gen.pollinations.ai/v1/images/generations" \
    -H "Authorization: Bearer $API_KEY" \
    -H "Content-Type: application/json" \
    -d "{\"model\":\"black-forest-labs/flux.1-schnell\",\"prompt\":\"${PROMPT}\",\"size\":\"${WIDTH}x${HEIGHT}\",\"response_format\":\"b64_json\"}" \
    -o "$RESPONSE_FILE"

  python3 - "$OUT" "$RESPONSE_FILE" <<'PYEOF'
import json, sys, base64, os
out_path = sys.argv[1]
resp_path = sys.argv[2]
with open(resp_path) as f:
    data = json.load(f)
if data.get("data") and data["data"][0].get("b64_json"):
    with open(out_path, "wb") as f:
        f.write(base64.b64decode(data["data"][0]["b64_json"]))
    size = os.path.getsize(out_path)
    print(f"[gen-image] Done: {out_path} ({size} bytes)")
else:
    print(f"[gen-image] ERROR: no image in response", file=sys.stderr)
    sys.exit(1)
PYEOF
else
  # No-key mode: Pollinations public GET endpoint (lower quality)
  echo "[gen-image] Mode: free (no key) — lower quality"
  echo "[gen-image] Tip: set POLLINATIONS_API_KEY=sk_... for FLUX quality"
  echo "[gen-image] Prompt: $PROMPT"
  echo "[gen-image] Size: ${WIDTH}x${HEIGHT}"
  echo "[gen-image] Output: $OUT"

  URL="https://image.pollinations.ai/prompt/${ENCODED_PROMPT}?width=${WIDTH}&height=${HEIGHT}&nologo=true"

  curl -fsS --max-time 120 "$URL" -o "$OUT"

  if [ -f "$OUT" ] && [ "$(stat -c %s "$OUT")" -gt 0 ]; then
    echo "[gen-image] Done: $OUT ($(stat -c %s "$OUT") bytes)"
    file "$OUT"
  else
    echo "[gen-image] ERROR: failed to download image" >&2
    exit 1
  fi
fi
