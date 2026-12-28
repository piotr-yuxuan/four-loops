# SPDX-License-Identifier: EUPL-1.2
"""The two versions of kb-mcp, each run as a command, in a home of its own.

Neither meets a model that says what words mean: the address given for one is a port where
nothing listens, so both search by words alone.
"""

from __future__ import annotations

import os
import re
import subprocess
from dataclasses import dataclass
from pathlib import Path

OLD, NEW = "0.1.27", "0.2.1"
# The port of the protocol discard, where nothing listens on a machine of today.
NO_MODEL = "http://127.0.0.1:9"
LONGEST_S = 1_800
SITE = "invented.atlassian.net"
MORE = re.compile(r'cursor="([^"]+)"\)\s*$')


@dataclass(frozen=True)
class Program:
    """One version, the folder where it is installed, and the one where its copy goes."""

    version: str
    checkout: Path
    folder: Path

    def environ(self, sandbox: Path, *, site: bool) -> dict[str, str]:
        """Give all of its environment: its settings, and folders that are nobody's."""
        home = self.folder / "home"
        settings = {
            "KB_MCP_DATA_DIR": str(self.folder / "copy"),
            "KB_MCP_MODEL_URL": NO_MODEL,
        }
        if self.version == OLD:
            settings = {
                "KB_MCP_DATA_DIR": str(self.folder / "copy"),
                "KB_MCP_EMBEDDING_URL": f"{NO_MODEL}/v1",
                "KB_MCP_SEARCH_MODE": "lexical",
            } | (old_site() if site else old_folders(sandbox))
        elif site:
            settings |= {
                "KB_MCP_SITE": SITE,
                "KB_MCP_SITE_EMAIL": "nobody@example.invalid",
                "KB_MCP_SITE_TOKEN": "invented",
            }
        return settings | {
            "HOME": str(home),
            "LANG": "C.UTF-8",
            "PATH": os.environ["PATH"],
            # Compiled once, as for whoever uses it, and not in the clone, which stays as it is.
            "PYTHONPYCACHEPREFIX": str(home / "compiled"),
            **{
                f"XDG_{kind}_HOME": str(home / kind.lower())
                for kind in ("CACHE", "CONFIG", "DATA", "STATE")
            },
        }

    @property
    def command(self) -> str:
        """Give the path of its command."""
        return str(self.checkout / ".venv" / "bin" / "kb-mcp")

    def setup(self, sandbox: Path, *, site: bool) -> list[list[str]]:
        """Say what makes a copy the first time, of the sandbox's folders or of its site."""
        if self.version == OLD:
            fetched, prepared = (
                (["confluence", "jira", "--since", "all"], ["confluence", "jira"])
                if site
                else (["worklog"], ["worklog", "chat"])
            )
            return [
                ["fetch", *fetched, "--yes"],
                ["prepare", *prepared, "--yes"],
                ["index", "--yes"],
            ]
        followed = (
            [["confluence", SITE, "QM"], ["jira", SITE, "ENG", "PRB"]]
            if site
            else [[kind, str(sandbox / kind)] for kind in ("chat", "worklog")]
        )
        return [*(["follow", *one, "--yes"] for one in followed), ["refresh", "--yes"]]


def old_folders(sandbox: Path) -> dict[str, str]:
    """Name to the old version the folders that it follows."""
    return {
        f"KB_MCP_SOURCES__{kind.upper()}__PATH": str(sandbox / kind) for kind in ("chat", "worklog")
    }


def old_site() -> dict[str, str]:
    """Name to the old version the site that it reads, as two sources."""
    said = {"SITE": f"https://{SITE}", "EMAIL": "nobody@example.invalid", "API_TOKEN": "invented"}
    return {
        f"KB_MCP_SOURCES__{source}__{name}": value
        for source in ("CONFLUENCE", "JIRA")
        for name, value in said.items()
    } | {
        "KB_MCP_SOURCES__CONFLUENCE__SPACES": '["QM"]',
        "KB_MCP_SOURCES__JIRA__PROJECTS": '["ENG", "PRB"]',
    }


def run(command: list[str], environ: dict[str, str]) -> str:
    """Run a command to its end and give what it answered, or stop with what it complained of."""
    done = subprocess.run(
        command, env=environ, capture_output=True, text=True, timeout=LONGEST_S, check=False
    )
    if done.returncode:
        raise SystemExit(f"{command[1:]} ended with {done.returncode}:\n{done.stderr[-2_000:]}")
    return done.stdout
