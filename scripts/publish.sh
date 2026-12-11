#!/usr/bin/env bash
# Publică proiectul pe GitHub și creează problemele de pornire.
# Se rulează o singură dată, din rădăcina proiectului (Git Bash merge).
# Cere: git și gh (autentificat cu `gh auth login`).
set -euo pipefail

REPO="${1:-chiuta/TURNIR}"          # schimbă numele dacă alegi altul
NAME="Alexio"
EMAIL="alexio@trom.tf"

cd "$(dirname "$0")/.."
command -v gh >/dev/null || { echo "Lipsește gh (GitHub CLI)."; exit 1; }
[ -f Cargo.toml ] || { echo "Rulează din proiectul TURNIR."; exit 1; }

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

if [ ! -d .git ]; then
  git init -b main
fi
git config user.name "$NAME"
git config user.email "$EMAIL"
git add -A
git commit -m "TURNIR 0.10.0: platformă de turnee e-sports și DUEL (clean-room, Apache-2.0)" || echo "Nimic nou de înregistrat."

if gh repo view "$REPO" >/dev/null 2>&1; then
  git remote get-url origin >/dev/null 2>&1 || git remote add origin "https://github.com/$REPO.git"
  git push -u origin main
else
  gh repo create "$REPO" --public --source . --push \
    --description "Turnee e-sports pentru jocuri existente + DUEL, joc 1v1 cu netcode rollback. Clean-room, Rust, Apache-2.0."
fi

# Problemele de pornire: o problemă pentru fiecare rând numerotat din docs/ISSUES.md.
if [ "$(gh issue list -R "$REPO" --state all --limit 1 --json number --jq length)" = "0" ]; then
  grep -E '^[0-9]+\. \*\*' docs/ISSUES.md | while IFS= read -r line; do
    title="$(printf '%s' "$line" | sed -E 's/^[0-9]+\. \*\*([^*]+)\*\*.*/\1/')"
    body="$(printf '%s' "$line" | sed -E 's/^[0-9]+\. \*\*[^*]+\*\* — //')"
    gh issue create -R "$REPO" --title "$title" --body "$body" >/dev/null
    echo "Problemă creată: $title"
  done
else
  echo "Depozitul are deja probleme; nu creez altele."
fi
# Pagina de prezentare: GitHub Pages construit de fluxul „Site” (.github/workflows/pages.yml).
gh api -X POST "repos/$REPO/pages" -f build_type=workflow >/dev/null 2>&1 || true
gh workflow run pages.yml -R "$REPO" >/dev/null 2>&1 || true
echo "Site: https://$(echo "$REPO" | cut -d/ -f1 | tr 'A-Z' 'a-z').github.io/$(echo "$REPO" | cut -d/ -f2)/ (apare după câteva minute)"
echo "Pentru turnir.chiuta.ro: adaugă domeniul în Settings → Pages și un CNAME în DNS."
echo "Versiune cu binare: gh workflow run release.yml -R $REPO -f tag=v0.10.0-alpha.1"
echo "Gata: https://github.com/$REPO"
