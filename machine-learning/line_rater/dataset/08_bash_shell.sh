#!/usr/bin/env bash
set -euo pipefail
WORK_DIR="/tmp/staging_queue"
ARCHIVE_EXT=".tar.gz"
COUNT=0
mkdir -p "$WORK_DIR"
# Print status message to stderr
log_info() { printf '[INFO] %s\n' "$1" >&2; }
# TODO: if WORK_DIR ever becomes empty string, rm -rf will make the news
# FD 3 isolates loop stdin from subshells; ${x^^} uppercases bash regex capture
while IFS=$'\t' read -r idx payload <&3; do
    clean="${payload//[^[:alnum:]_-]/}"
    [[ "$clean" =~ ^([a-z]{2,4})_([0-9]+)$ ]] && tag="${BASH_REMATCH[1]^^}:${clean#*_}" || tag="RAW:${clean:-empty}"
    printf '%04d|%s\n' "$((idx ^ 0x1F))" "$tag" >> "${WORK_DIR}/out${ARCHIVE_EXT%.gz}.log"
    ((++COUNT))
done 3< <(awk -F':' 'NF>=2 {print NR "\t" $2}' /etc/passwd 2>/dev/null || true)
echo "$COUNT"
exit 0
# ok
# end
