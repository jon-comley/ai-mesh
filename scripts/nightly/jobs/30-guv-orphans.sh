#!/usr/bin/env bash
# guv's floaty data count (guv job 43, Jon, 1 Dec 2026: "the last thing we can
# afford is floaty data"): runs guv's scripts/orphans.ts against the DEV project
# only and prints how many documents name a parent that has gone, by kind.
#
# READ ONLY: orphans.ts writes and deletes nothing. The project is fixed here
# to vanround-guv-20d13; production is only on Jon's word, so it is not an
# option.
#
# lenovo1 has no access to the guv repo (no GitHub key), so the two files the
# script needs are taken from mac1's clone at origin/main by git archive (no
# fetch, nothing in mac1's working tree touched). If mac1 does not answer, the
# last copy runs and the report says so. firebase-admin and tsx live in
# ~/.ai-mesh/guv-orphans/node_modules, installed once. Credentials: the
# application default ones (~/.config/gcloud), quota project the dev project.
#
# Orphans found is a report, not a failure (dev holds old ones from the seed
# tools, guv 1d71f8ca): the job fails only when the count could not be made.
# Each night's total goes to ~/.ai-mesh/guv-orphans/counts.log.
set -u
PROJECT=vanround-guv-20d13
DIR="$HOME/.ai-mesh/guv-orphans"
mkdir -p "$DIR"
cd "$DIR" || exit 1

FILES="scripts/orphans.ts functions/src/lib/companyCollections.ts"
if ssh -o BatchMode=yes -o ConnectTimeout=10 mac1 "git -C ~/guv archive origin/main $FILES" > src.tar.new 2>/dev/null \
    && [ -s src.tar.new ] && tar -xf src.tar.new; then
    AT=$(ssh -o BatchMode=yes -o ConnectTimeout=10 mac1 'git -C ~/guv rev-parse --short origin/main' 2>/dev/null)
    echo "orphans.ts from mac1 ~/guv origin/main ${AT:-?}"
else
    [ -f scripts/orphans.ts ] || { echo "mac1 did not answer and there is no earlier copy of orphans.ts"; exit 1; }
    echo "mac1 did not answer: running the last copy of orphans.ts"
fi
rm -f src.tar.new

if [ ! -x node_modules/.bin/tsx ] || [ ! -d node_modules/firebase-admin ]; then
    [ -f package.json ] || echo '{"private":true,"type":"commonjs"}' > package.json
    npm install --silent --no-audit --no-fund firebase-admin@^13.10.0 tsx@^4.23.13 || exit 1
fi

OUT=$(node_modules/.bin/tsx scripts/orphans.ts --project "$PROJECT" --first 3)
RC=$?
echo "$OUT"
case $RC in
    0|1)
        TOTAL=$(printf '%s\n' "$OUT" | sed -n "s/^$PROJECT: \([0-9]*\) orphans\.$/\1/p" | tail -1)
        echo "$(date -u +%FT%TZ) ${TOTAL:-?}" >> counts.log
        exit 0 ;;
    *)
        echo "orphans.ts could not count (rc $RC)"
        exit 1 ;;
esac
