#!/usr/bin/env bash
# SPDX-License-Identifier: EUPL-1.2
#
# Renders the documentation as a book, target/book/_book/index.html, which opens without a server.  `make book` runs
# it, in the shell that has Quarto and lychee.
#
# README.md is the first page, without its title, which is the book's.  Each page is written under `.qmd`, the ending in
# which Quarto draws Mermaid.  Quarto says nothing of a link to a file or a heading that does not exist, so lychee
# refuses it first; a page that _quarto.yml does not list is refused too.
#
# Quarto has no book in several languages, so each language is a book of its own, rendered beside the others: English at
# the root, a translation in the folder of its name.  Its pages, README.<language>.md and docs/<language>/, are laid out
# in target/book/<language>/ as the English ones are, so that a page has the same address in each book.  The last line of
# a translation names the text that it translates: where the English page has changed since, this script says so, and the
# page too.  An English page that has no translation yet stands in its place.
set -euo pipefail
shopt -s nullglob
cd "$(dirname "$0")/../.."
book=target/book
translations=(fr zh-TW zh-CN)

# A diagram that is out of step with its source stops the book.
python3 docs/diagrams/build.py --check

lychee --offline --include-fragments --no-progress README*.md AGENTS.md docs/{tutorials,how-to,reference,why,decisions} \
  "${translations[@]/#/docs/}"

# A page as the book has it, in the standard output: the links of a translation lead where the English ones do.
laid_out() {
  local links=()
  [ "$2" = en ] || links=(-e "s|docs/$2/|docs/|g" -e "s|README\.$2\.md|README.md|g" -e 's|](\.\./\.\./|](../|g')
  sed -e 's/^```mermaid$/```{mermaid}/' "${links[@]}" "$1"
}

# Whether an English page has changed since this translation of it.
behind() {
  local mark
  mark=$(sed -n '$s/^<!-- translates \([0-9a-f]\{40\}\) -->$/\1/p' "$1")
  [ -n "$mark" ] || { echo "$1: its last line does not name the English text that it translates" >&2; exit 1; }
  [ "$mark" != "$(git hash-object "$2")" ] || return 1
  echo "$1 is behind its English page: git diff $mark $2" >&2
}

rm -rf "$book"
for language in en "${translations[@]}"; do
  project=$book/$language readme=README.$language.md pages=docs/$language count=0
  [ "$language" != en ] || readme=README.md pages=docs
  mkdir -p "$project/docs/diagrams"
  cp "$pages"/diagrams/*.svg "$project/docs/diagrams/"
  cp "$pages/social-media-preview.png" "$project/docs/"
  cp docs/book/*.scss docs/book/*.lua docs/book/fonts.html docs/book/alloy.xml "$project/"
  sed 's/\.md$/.qmd/' docs/book/_quarto.yml > "$project/_quarto.yml"

  for page in "$pages"/{tutorials,how-to,reference,why,decisions}/*.md; do
    [ -e "docs/${page#"$pages"/}" ] || { echo "$page: translates a page that is gone, docs/${page#"$pages"/}" >&2; exit 1; }
  done
  for english in README.md docs/{tutorials,how-to,reference,why,decisions}/*.md; do
    page=$readme copy=$project/index.qmd
    if [ "$english" != README.md ]; then
      page=$pages/${english#docs/}
      copy=$project/${english%.md}.qmd
      grep -q -- "- $english\$" docs/book/_quarto.yml || { echo "$english: not listed in docs/book/_quarto.yml" >&2; exit 1; }
      mkdir -p "$(dirname "$copy")"
    fi
    if [ ! -e "$page" ]; then
      echo "$page: not translated yet, $english stands in its place" >&2
      # The sections that it names have other names in the pages around it.
      laid_out "$english" en | sed 's/\(]([^)#:]*\.md\)#[^)]*)/\1)/g' > "$copy"
      continue
    fi
    laid_out "$page" "$language" > "$copy"
    if [ "$language" != en ] && behind "$page" "$english"; then
      sed -i '0,/^# /s/^# .*/&\n\n::: {.behind}\n{{< meta behind >}}\n:::/' "$copy"
    fi
    count=$((count + 1))
  done
  # The first page leaves its title to the book, and its line of languages to the menu.
  sed -i -e 1d -e '/^\(\*\*\|\[\)English.*README\./d' "$project/index.qmd"
  echo "$language: $count pages"
  [ "$language" != en ] || continue
  # A translation has a page of its own, its lexicon, one folder nearer the root than the others.
  sed 's|](\.\./|](|g' "$pages/lexicon.md" > "$project/docs/lexicon.qmd"

  # The words of the book's own.  One that is not found has changed in English, and would stay so.
  while IFS= read -r rule; do
    [ -n "$(sed -n "${rule}p" "$project/_quarto.yml")" ] || { echo "docs/book/$language.sed: not found: $rule" >&2; exit 1; }
    sed -i "$rule" "$project/_quarto.yml"
  done < <(grep '^s|' "docs/book/$language.sed")
done

# The books are rendered at once.  Each keeps its own cache, since Quarto makes the file of its styles only once.
# A shell's background job is deaf to Ctrl-C, so the whole group is told to end.
trap 'trap - TERM; kill 0' INT
declare -A renders
for language in en "${translations[@]}"; do
  (cd "$book/$language" && XDG_CACHE_HOME=$PWD/../../book-cache/$language quarto render > render.log 2>&1) &
  renders[$language]=$!
done
for language in en "${translations[@]}"; do
  wait "${renders[$language]}" || { cat "$book/$language/render.log" >&2; failed=1; }
done
[ -z "${failed:-}" ]

mv "$book/en/_book" "$book/_book"
for language in "${translations[@]}"; do mv "$book/$language/_book" "$book/_book/$language"; done
echo "$book/_book/index.html"
