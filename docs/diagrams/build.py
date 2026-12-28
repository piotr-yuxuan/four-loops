# SPDX-License-Identifier: EUPL-1.2
"""The diagrams of the documentation, each in a light and a dark version, from one source.

    python3 docs/diagrams/build.py            writes <name>-light.svg and <name>-dark.svg for each src/<name>.svg
    python3 docs/diagrams/build.py --check    writes nothing, and fails where one of them is out of step

A source is an SVG without colors of its own: `{ink}` stands for a color of `colors.toml`, whose palette is that of the
social media preview, and its classes are those of STYLE. The line `<!-- style -->` gives way to them, with the fonts, which
an image cannot load from elsewhere.
"""

import base64
import re
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
FACES = (("Geist", 400, "Geist-Regular"), ("Geist", 600, "Geist-SemiBold"), ("Geist Mono", 500, "GeistMono-Medium"))
SANS, MONO = "Geist, 'Helvetica Neue', Arial, sans-serif", "'Geist Mono', ui-monospace, Menlo, Consolas, monospace"
STYLE = f"""
.name {{ font: 600 17px {SANS}; fill: {{ink}}; }}
.big {{ font: 600 24px {SANS}; fill: {{ink}}; letter-spacing: -0.4px; }}
.sub {{ font: 400 14px {SANS}; fill: {{muted}}; }}
.code {{ font: 500 14px {MONO}; fill: {{ink}}; }}
.label {{ font: 500 13px {MONO}; fill: {{soft}}; }}
.eyebrow {{ font: 500 12px {MONO}; fill: {{soft}}; letter-spacing: 1.4px; }}
.on-bar {{ fill: {{on_bar}}; }}
.hot {{ fill: {{accent}}; }}
.middle {{ text-anchor: middle; }}
.end {{ text-anchor: end; }}
.box {{ fill: {{paper}}; stroke: {{ink}}; stroke-width: 1.2; }}
.raised {{ fill: {{raised}}; stroke: {{rule}}; stroke-width: 1.2; }}
.bar {{ fill: {{bar}}; stroke: {{edge}}; stroke-width: 1.2; }}
.hub {{ fill: {{hub}}; }}
.on-hub {{ fill: {{on_hub}}; }}
.ghost {{ fill: none; stroke: {{soft}}; stroke-width: 1.2; stroke-dasharray: 5 4; }}
.mask {{ fill: {{paper}}; }}
.line {{ fill: none; stroke: {{muted}}; stroke-width: 1.6; marker-end: url(#arrow); }}
.line-hot {{ fill: none; stroke: {{accent}}; stroke-width: 2.8; marker-end: url(#arrow-hot); }}
.line-back {{ fill: none; stroke: {{soft}}; stroke-width: 1.4; stroke-dasharray: 5 4; marker-end: url(#arrow-back); }}
.rule {{ fill: none; stroke: {{rule}}; stroke-width: 1.2; }}
"""


def arrow(name, color):
    return (
        f'<marker id="{name}" markerWidth="9" markerHeight="8" refX="8" refY="4" orient="auto" markerUnits="userSpaceOnUse">'
        f'<path d="M0 0L9 4L0 8Z" fill="{{{color}}}"/></marker>'
    )


def drawn(source, colors):
    """The source with its style, its fonts and these colors; a name that is no color is an error."""
    faces = "".join(
        f"@font-face{{font-family:'{family}';font-weight:{weight};src:url(data:font/woff2;base64,"
        f"{base64.b64encode((HERE / 'fonts' / f'{file}.woff2').read_bytes()).decode()})}}\n"
        for family, weight, file in FACES
    )
    arrows = arrow("arrow", "muted") + arrow("arrow-hot", "accent") + arrow("arrow-back", "soft")
    if source.count("<!-- style -->") != 1:
        raise ValueError("it has no single line `<!-- style -->`")
    styled = source.replace("<!-- style -->", f"<defs>{arrows}</defs>\n<style>{STYLE}</style>")
    colored = re.sub(r"\{(\w+)\}", lambda name: colors[name[1]], styled)
    return colored.replace("<style>", f"<style>\n{faces}", 1)


def main():
    palettes = tomllib.loads((HERE / "colors.toml").read_text())
    stale = []
    for source in sorted((HERE / "src").glob("*.svg")):
        for theme, colors in palettes.items():
            target = HERE / f"{source.stem}-{theme}.svg"
            try:
                text = drawn(source.read_text(), colors)
            except (KeyError, ValueError) as wrong:
                sys.exit(f"{source.relative_to(HERE)}: {wrong}")
            if not target.exists() or target.read_text() != text:
                stale.append(target.name)
                if "--check" not in sys.argv:
                    target.write_text(text)
    if "--check" in sys.argv and stale:
        sys.exit(f"out of step with src/, run docs/diagrams/build.py: {', '.join(stale)}")
    print(f"{'written' if stale else 'in step'}: {', '.join(stale) or 'every diagram'}")


main()
