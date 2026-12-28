#!/usr/bin/env bash
#
# Writes tests/suites/canonical-hashes/datasets.nq again, with the hashes that implementations of RDFC-1.0 in other languages give.
#
#   bash tests/oracles/languages/make-hashes.sh
#
# It needs python3, node, go and ruby. The implementations are installed into a temporary directory, which is removed at the end.
# A hash is kept if at least two of the three give it. A dataset that is too much work for them, or on which they differ, is left
# out.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
work="$(mktemp -d)"
trap 'chmod -R u+w "$work" && rm -rf "$work"' EXIT
export GOPATH="$work/go" GEM_HOME="$work/gems" GEM_PATH="$work/gems"

python3 -I "$here/make-datasets.py" > "$work/datasets.nq"

cp "$here"/canonicalize.* "$work"
cd "$work"
npm install --silent --ignore-scripts --no-audit --no-fund rdf-canonize@5.0.0
go mod init canonicalize 2> /dev/null
go get github.com/piprate/json-gold@v0.9.1 2> /dev/null
go mod tidy 2> /dev/null
gem install --silent --no-document rdf-normalize:0.7.0

node canonicalize.mjs datasets.nq > node.txt 2> node.log &
go run canonicalize.go datasets.nq > go.txt 2> go.log &
ruby canonicalize.rb datasets.nq > ruby.txt 2> ruby.log &
wait

python3 -I "$here/make-datasets.py" node.txt go.txt ruby.txt > "$here/../../suites/canonical-hashes/datasets.nq"
grep -c '^# ' "$here/../../suites/canonical-hashes/datasets.nq"
