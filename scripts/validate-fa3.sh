#!/bin/sh
# Validate FA(3) invoice XML against the official XSD (Ministry of Finance).
#
#   sh scripts/validate-fa3.sh <file.xml> [<file.xml> ...]
#
# On first run, downloads the 4 schema files into ./in/fa3-xsd/ (gitignored)
# and checks them against pinned SHA-256 hashes. Validation itself runs
# offline (xmllint --nonet): a local XML catalog redirects the schema's
# http://crd.gov.pl/ imports to the downloaded copies.
#
# Used by `cargo test` (ksef-core/tests/fa3.rs) and for manual checks.
# Requires: xmllint (macOS: preinstalled; Debian/Ubuntu: libxml2-utils), curl.

set -eu

die() {
    echo "validate-fa3: $*" >&2
    exit 1
}

[ "$#" -ge 1 ] || {
    echo "usage: sh scripts/validate-fa3.sh <file.xml> [<file.xml> ...]" >&2
    exit 2
}

ROOT=$(cd "$(dirname "$0")/.." && pwd)
DIR="$ROOT/in/fa3-xsd"
BASE="http://crd.gov.pl"
MAIN_XSD="$DIR/crd.gov.pl/wzor/2025/06/25/13775/schemat.xsd"

command -v xmllint >/dev/null 2>&1 \
    || die "xmllint not found (macOS: preinstalled; Debian/Ubuntu: apt install libxml2-utils)"

sha256() {
    if command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | cut -d ' ' -f 1
    elif command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d ' ' -f 1
    else
        die "neither shasum nor sha256sum found"
    fi
}

# Download (if missing) and verify each schema file.
# Format: <path under http://crd.gov.pl/> <sha256>
while read -r path hash; do
    [ -n "$path" ] || continue
    dest="$DIR/crd.gov.pl/$path"

    if [ ! -f "$dest" ]; then
        command -v curl >/dev/null 2>&1 || die "curl not found (needed to download $path)"
        mkdir -p "$(dirname "$dest")"
        echo "validate-fa3: downloading $BASE/$path" >&2
        # Download to a temp name so a failed or partial download never
        # looks like a cached schema on the next run.
        curl -fsSL --max-time 60 -o "$dest.part" "$BASE/$path" \
            || { rm -f "$dest.part"; die "download failed: $BASE/$path"; }
        mv "$dest.part" "$dest"
    fi

    actual=$(sha256 "$dest")
    [ "$actual" = "$hash" ] || die "SHA-256 mismatch for $path
  expected: $hash
  actual:   $actual
The file changed upstream or is corrupted. Delete $DIR and re-run;
if it still mismatches, the Ministry published a new schema: review it
and update the pinned hash in this script."
done <<EOF
wzor/2025/06/25/13775/schemat.xsd b646b6b525f51adf1bb2545f111fc8ca6e7aa6dd2f98948f1667d3695c06d958
xml/schematy/dziedzinowe/mf/2022/01/05/eD/DefinicjeTypy/StrukturyDanych_v10-0E.xsd 1137ce6e3c11c2b9ef3f05e4e72d6dcd6b4fa94908ea558f2ba15de0259bb2aa
xml/schematy/dziedzinowe/mf/2022/01/05/eD/DefinicjeTypy/ElementarneTypyDanych_v10-0E.xsd 8a531cb181d3e298d11b28766655ae91fee2d7851440095932ffc82137ed2be1
xml/schematy/dziedzinowe/mf/2022/01/05/eD/DefinicjeTypy/KodyKrajow_v10-0E.xsd 1d41a1b3184188f2d20a51d3afde26204dda182ec5dacf018204dcc9870dc644
EOF

# Catalog: map the schema's absolute import URLs to the local mirror.
# Relative rewritePrefix resolves against the catalog file's own location.
cat >"$DIR/catalog.xml" <<'EOF'
<?xml version="1.0"?>
<catalog xmlns="urn:oasis:names:tc:entity:xmlns:xml:catalog">
  <rewriteURI uriStartString="http://crd.gov.pl/" rewritePrefix="crd.gov.pl/"/>
  <rewriteSystem systemIdStartString="http://crd.gov.pl/" rewritePrefix="crd.gov.pl/"/>
</catalog>
EOF

export XML_CATALOG_FILES="$DIR/catalog.xml"
exec xmllint --nonet --noout --schema "$MAIN_XSD" "$@"
