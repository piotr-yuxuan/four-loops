# SPDX-License-Identifier: EUPL-1.2
"""Have one version of kb-mcp read the wiki and the issues of the invented company.

    CHECKOUT/.venv/bin/python invented_site.py SANDBOX COMMAND ...

It runs COMMAND of the kb-mcp that this Python has installed, in this process, and answers every
request that it makes from SANDBOX/corpus and SANDBOX/jira, so that nothing goes over a network.
It imitates what both versions ask of a real site: lists, and each text as HTML, made of the same
Markdown for both. Where the real site would show a panel, it shows one, and the dates are all one.
"""

from __future__ import annotations

import os
import posixpath
import re
import sys
from functools import partial
from importlib.metadata import version
from pathlib import Path

import httpx
import yaml
from markdown_it import MarkdownIt
from programs import NEW, SITE

WHO = {"accountId": "account-1", "displayName": "Quillmoor Wiki", "accountType": "atlassian"}
WHEN = "2026-10-20T09:00:00.000+0000"
SPACE = {"id": "1", "key": "QM", "name": "Quillmoor handbook"}
# What GitHub calls a note, and the panel of Confluence that shows it.
PANELS = {"NOTE": "information", "TIP": "tip", "IMPORTANT": "note", "WARNING": "warning"}
PANEL = re.compile(rf"<blockquote>\s*<p>\[!({'|'.join(PANELS)})\]\s*(.*?)</blockquote>", re.DOTALL)
WRITER = MarkdownIt("commonmark").enable("table")


def shown(markdown: str, base: str, pages: dict[str, str]) -> str:
    """Write Markdown as the site shows it; `base` is where its links to other pages begin."""

    def link(found: re.Match[str]) -> str:
        path = posixpath.normpath(posixpath.join(base, found[1])).removeprefix("corpus/")
        return f'href="https://{SITE}/wiki/spaces/QM/pages/{pages[path]}/Title"'

    def panel(found: re.Match[str]) -> str:
        kind = "confluence-information-macro"
        return (
            f'<div class="{kind} {kind}-{PANELS[found[1]]}"><div class="{kind}-body"><p>{found[2]}'
            "</div></div>"
        )

    return PANEL.sub(panel, re.sub(r'href="([^":]+\.md)"', link, WRITER.render(markdown)))


def parted(text: str) -> tuple[dict, str]:
    """Part a file into what it says of itself and its text."""
    head, _, body = text.removeprefix("---\n").partition("\n---\n")
    return yaml.safe_load(head), body


def read_pages(corpus: Path) -> dict[str, dict]:
    """Read every page, by its path."""
    keys = [one.relative_to(corpus).as_posix() for one in sorted(corpus.rglob("*.md"))]
    numbers = {key: str(1000 + at) for at, key in enumerate(keys)}
    pages = {}
    for key, number in numbers.items():
        said, body = parted((corpus / key).read_text(encoding="utf-8"))
        folder, _, name = key.rpartition("/")
        above = "index.md" if name == "index.md" else f"{folder}/index.md"
        pages[key] = {
            "id": number,
            "title": said["title"],
            "status": "current",
            "spaceId": SPACE["id"],
            "authorId": WHO["accountId"],
            "createdAt": WHEN,
            "parentId": numbers[above] if key != "index.md" else None,
            "parentType": "page" if key != "index.md" else None,
            "version": {"number": 1, "createdAt": WHEN, "authorId": WHO["accountId"]},
            "labels": {"results": []},
            "body": shown(body, f"corpus/{folder}", numbers),
            "_links": {"webui": f"/spaces/QM/pages/{number}/Title"},
        }
    return pages


def read_issues(jira: Path, pages: dict[str, str]) -> dict[str, dict]:
    """Read every issue, by its key: the tickets, then the ideas."""
    raised = []
    for path in sorted((jira / "eng").glob("*.yaml")):
        said = yaml.safe_load(path.read_text(encoding="utf-8"))
        epic = {"type": "Epic", "status": "In Progress", "priority": "Medium", **said["epic"]}
        raised += [(epic, None), *((one, epic) for one in said["tickets"])]
    for number, path in enumerate(sorted((jira / "ideas").glob("*.md")), 1):
        said, body = parted(path.read_text(encoding="utf-8"))
        idea = {"key": f"PRB-{number}", "type": "Idea", "status": "To Do", "priority": "Medium"}
        raised.append((idea | said | {"labels": [], "description": body}, None))
    return {one["key"]: issue(one, epic, pages) for one, epic in raised}


def issue(said: dict, epic: dict | None, pages: dict[str, str]) -> dict:
    """Give an issue as the site does, with its comments."""
    html = partial(shown, base="jira/eng", pages=pages)
    number = said["key"].replace("ENG-", "1").replace("PRB-", "2")
    above = epic and {"id": "0", "key": epic["key"], "fields": {"summary": epic["summary"]}}
    return {
        "id": number,
        "key": said["key"],
        "fields": {
            "summary": said["summary"],
            "created": WHEN,
            "updated": WHEN,
            "status": {"name": said["status"]},
            "issuetype": {"name": said["type"]},
            "priority": {"name": said["priority"]},
            "project": {"key": said["key"].partition("-")[0]},
            "labels": said["labels"],
            **dict.fromkeys(("reporter", "creator"), WHO),
            "assignee": None,
            "parent": above,
            "attachment": [],
            "issuelinks": [],
        },
        "renderedFields": {"description": html(said["description"])},
        "comments": [
            {"id": f"{number}{at}", "author": WHO, "created": WHEN, "renderedBody": html(text)}
            for at, text in enumerate(said.get("comments", ()))
        ],
    }


class Site:
    """The wiki and the issues, answered as the real site would."""

    def __init__(self, sandbox: Path) -> None:
        """Read all of it."""
        pages = read_pages(sandbox / "corpus")
        numbers = {key: page["id"] for key, page in pages.items()}
        self.pages = {page["id"]: page for page in pages.values()}
        self.issues = read_issues(sandbox / "jira", numbers)
        self.routes = (
            (r"/wiki/rest/api/user/current|/rest/api/3/myself", lambda _: WHO),
            (r"/wiki/rest/api/user/bulk", lambda _: {"results": [WHO]}),
            (r"/wiki/api/v2/spaces", lambda _: {"results": [SPACE]}),
            (r"/wiki/api/v2/spaces/1/pages", lambda _: self.listed()),
            (r"/wiki/api/v2/spaces/1/blogposts|/wiki/api/v2/pages/\d+/attachments", self.nothing),
            (r"/wiki/api/v2/pages/(\d+)", self.page),
            (r"/rest/api/3/project/(\w+)", lambda asked: {"key": asked.url.path.split("/")[-1]}),
            (r"/rest/api/3/search/jql", self.search),
            (r"/rest/api/3/issue/[\w-]+", self.issue),
            (r"/rest/api/3/issue/[\w-]+/comment", self.comments),
        )

    def __call__(self, asked: httpx.Request) -> httpx.Response:
        """Answer one request; there is no model's server, nor any other host."""
        if asked.url.host != SITE:
            message = f"{asked.url.host} is not here"
            raise httpx.ConnectError(message)
        for path, answer in self.routes:
            if re.fullmatch(path, asked.url.path):
                return httpx.Response(200, json=answer(asked))
        return httpx.Response(404, json={})

    @staticmethod
    def nothing(_: httpx.Request) -> dict:
        """Give an empty list."""
        return {"results": [], "_links": {}}

    def listed(self) -> dict:
        """List the pages without their texts."""
        return {"results": [one | {"body": {}} for one in self.pages.values()], "_links": {}}

    def page(self, asked: httpx.Request) -> dict:
        """Give a page, its text in the form that was asked for."""
        page = self.pages[asked.url.path.rpartition("/")[2]]
        form = asked.url.params.get("body-format", "view")
        return page | {"body": {form: {"value": page["body"]}}}

    def search(self, asked: httpx.Request) -> dict:
        """Give every issue of the project that was asked for, at once."""
        project = re.findall(r'project = "(\w+)"', asked.url.params["jql"])[0]
        found = [one for one in self.issues.values() if one["key"].startswith(f"{project}-")]
        return {"issues": found, "isLast": True}

    def issue(self, asked: httpx.Request) -> dict:
        """Give an issue by its key or its number."""
        name = asked.url.path.split("/")[5]
        return next(one for one in self.issues.values() if name in (one["key"], one["id"]))

    def comments(self, asked: httpx.Request) -> dict:
        """Give the comments of an issue, from where it was asked."""
        every = self.issue(asked)["comments"]
        start = int(asked.url.params["startAt"])
        return {"comments": every[start:], "startAt": start, "total": len(every)}


def main() -> int:
    """Run the command with the site in the place of the network."""
    sandbox, *command = sys.argv[1:]
    network = httpx.MockTransport(Site(Path(sandbox)))
    sys.argv[1:] = command
    if version("kb-mcp") == NEW:
        from kb_mcp.command import main as run
        from kb_mcp.world.settings import Machine

        return run(command, Machine(os.environ, Path.home(), transport=network))
    from kb_mcp.cli.main import main as run
    from kb_mcp.sources.atlassian.fetch import site

    # It would wait a fifth of a second between two requests, out of courtesy to a real site.
    site.client, site.INTERVAL_S = partial(site.client, transport=network), 0
    return run(command)


if __name__ == "__main__":
    sys.exit(main())
