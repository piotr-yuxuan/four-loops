#!/usr/bin/env bash
# SPDX-License-Identifier: EUPL-1.2
#
# Renders the documentation as a book, target/book/_book/index.html, which opens without a server.  `make book` runs
# it, in the shell that has Quarto and lychee.
#
# README.md is the first page, without its title, which is the book's.  Each page is written under `.qmd`, the ending in
# which Quarto draws Mermaid.  Quarto says nothing of a link to a file or a heading that does not exist, so lychee
# refuses it first; a page that _quarto.yml does not list is refused too.
set -euo pipefail
cd "$(dirname "$0")/../.."
book=target/book
pages=(docs/tutorials/*.md docs/how-to/*.md docs/reference/*.md docs/why/*.md docs/decisions/*.md)

# A diagram that is out of step with its source stops the book.
python3 docs/diagrams/build.py --check

lychee --offline --include-fragments --no-progress README.md AGENTS.md "${pages[@]}"

mkdir -p "$book/docs/diagrams"
cp docs/diagrams/*.svg "$book/docs/diagrams/"
tail -n +2 README.md | sed 's/^```mermaid$/```{mermaid}/' > "$book/index.qmd"
for page in "${pages[@]}"; do
  grep -q -- "- $page\$" docs/book/_quarto.yml || { echo "$page: not listed in docs/book/_quarto.yml" >&2; exit 1; }
  mkdir -p "$book/$(dirname "$page")"
  sed 's/^```mermaid$/```{mermaid}/' "$page" > "$book/${page%.md}.qmd"
done
cp docs/social-media-preview.png "$book/docs/"
cp docs/book/*.scss docs/book/*.lua docs/book/fonts.html docs/book/alloy.xml "$book/"
sed 's/\.md$/.qmd/' docs/book/_quarto.yml > "$book/_quarto.yml"
cd "$book"
quarto render
