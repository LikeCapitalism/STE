#!/bin/sh
set -eu

: "${FORGEJO_SERVER:?}"
: "${FORGEJO_REPOSITORY:?}"
: "${RELEASE_TOKEN:?}"
: "${RELEASE_TAG:?}"

API="$FORGEJO_SERVER/api/v1/repos/$FORGEJO_REPOSITORY"
AUTH="Authorization: token $RELEASE_TOKEN"

release_id() {
    curl -fsS -H "$AUTH" "$API/releases/tags/$RELEASE_TAG" 2>/dev/null \
        | grep -o '"id":[0-9]*' | head -n 1 | cut -d: -f2
}

id="$(release_id || true)"
if [ -z "$id" ]; then
    curl -fsS -X POST -H "$AUTH" -H "Content-Type: application/json" \
        -d "{\"tag_name\":\"$RELEASE_TAG\",\"name\":\"STE $RELEASE_TAG\"}" \
        "$API/releases" >/dev/null || true
    id="$(release_id)"
fi

for file in "$@"; do
    name="$(basename "$file")"
    existing="$(curl -fsS -H "$AUTH" "$API/releases/$id/assets" \
        | tr '{' '\n' | grep "\"name\":\"$name\"" | grep -o '"id":[0-9]*' | head -n 1 | cut -d: -f2 || true)"
    if [ -n "$existing" ]; then
        curl -fsS -X DELETE -H "$AUTH" "$API/releases/$id/assets/$existing" >/dev/null
    fi
    curl -fsS -X POST -H "$AUTH" -F "attachment=@$file" \
        "$API/releases/$id/assets?name=$name" >/dev/null
    echo "uploaded $name"
done
