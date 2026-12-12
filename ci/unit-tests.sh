#!/usr/bin/env bash
# AI DISCLOSURE: Written with help from Claude (Anthropic, 2026). Reviewed by Georges Ndongmo Ngepi.
# Unit tests run by GitHub Actions (.github/workflows/ci_cd.yaml) inside a clean container.
set -euo pipefail
docker run --rm -v "$PWD":/src -w /src rust:1.80.0 cargo test --release data::tests
