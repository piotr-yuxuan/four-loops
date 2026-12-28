"""One session of Claude Code behind two walls, for a trial, and what its record says.

    python3 evals/session.py [--model MODEL] [--plan PLAN] WORK RECORD REQUEST

It gives REQUEST to an agent that works in the folder WORK, writes all that is said to RECORD, one event a line, and prints how it
ended. With --plan, the steps of the file PLAN are played by a stand-in for the model (standin.py), which costs nothing.

The outer wall is `bwrap`, round the whole of Claude Code. The disk is read-only. `/tmp`, `/var/tmp`, `/run`, the home, each folder at the root of
the disk that no program needs, such as one of snapshots, and each copy of sources in Nix's store are empty but for what the session needs: WORK, always at /var/tmp/work, so that the prompts of two sessions are the same letter for letter, and
the login of Claude Code, `~/.claude` and `~/.claude.json`, which it may renew. The inner wall is Claude Code's own sandbox, round each
command of the agent: no network, no way out, an empty home. A permission keeps the file tools out of the home, and refuses the web tools.
No permission is asked for, nothing is remembered, and only the settings and the instructions of WORK are read.

A session that a caller keeps, to go on with it later, remembers as it would in real use: what Claude Code writes down of it, its transcript
and its automatic memory, goes to a private folder, which it sees at `~/.claude/projects` and may read again. All else in the home stays shut.
"""

import argparse
import contextlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import standin

HOME = Path.home()
WORK = Path("/var/tmp/work")
MODEL = "claude-opus-5-6"
TURNS, DOLLARS = 40, 2  # at which one session is stopped
SECONDS = 3600
WORKERS = "PYTEST_XDIST_AUTO_NUM_WORKERS"  # how many processes `pytest -n auto` starts, which a trial may bound
# The folders at the root of a disk without which programs do not run. Any other is shut: one may hold the last hours of the home, or another disk.
MACHINE = {"bin", "dev", "etc", "home", "lib", "lib64", "nix", "opt", "proc", "run", "sbin", "sys", "tmp", "usr", "var"}
ARGUMENT = 128 * 1024  # bytes at which Linux takes one argument of a command no more
LATE = "out of time"  # why a session ended that was stopped at its seconds
PROJECTS = HOME / ".claude" / "projects"  # where Claude Code keeps its sessions, and what it remembers of each project
# What the inner wall puts in WORK during each command, so that none is written there. They are no files, and `git add -A` fails on them.
MASKS = (".bash_profile", ".bashrc", ".claude", ".gitconfig", ".gitmodules", ".idea", ".mcp.json", ".profile", ".ripgreprc", ".vscode",
         ".zprofile", ".zshrc")
# What a session that is kept has no use for: other agents, other sessions, the owner's cloud, other folders.
ELSEWHERE = ("Agent", "Workflow", "SendMessage", "ListAgents", "RemoteTrigger", "CronCreate", "EnterWorktree")
SETTINGS = {
    # The web tools run in Claude Code itself, which the inner wall does not hold.
    "permissions": {"deny": ["WebFetch", "WebSearch", *(f"{tool}(/{HOME}/**)" for tool in ("Read", "Edit"))]},
    "sandbox": {
        "enabled": True, "failIfUnavailable": True, "allowUnsandboxedCommands": False, "autoAllowBashIfSandboxed": True,
        "filesystem": {"denyRead": [f"/{HOME}"]}, "network": {"allowedDomains": [], "strictAllowlist": True},
    },
}


def settings(login, projects, window, hook):
    """The settings of a session: SETTINGS, or for one that is kept, whose private folder is `projects`, the same with this folder alone open in
    the home, the size at which it is compacted, and a command for a hook to run before each command of the shell. Permissions know no
    pattern for all but one folder, so that each entry beside it is named; one that comes later is refused for want of a permission. A command
    needs none: the inner wall holds it, and one in ten would be refused, for a variable in it alone.
    It works alone and in WORK: it starts no other agents, whose work would fill their conversations and not its own, and nothing elsewhere."""
    if not projects:
        return SETTINGS
    shut = [HOME / ".claude.json", *(PROJECTS.parent / entry.name for entry in (login / ".claude").iterdir() if entry.name != PROJECTS.name)]
    denied = ["WebFetch", "WebSearch", *ELSEWHERE, *(f"{tool}(/{path}{end})" for tool in ("Read", "Edit") for path in shut for end in ("", "/**"))]
    sandbox = SETTINGS["sandbox"] | {"filesystem": SETTINGS["sandbox"]["filesystem"] | {"allowRead": [f"/{PROJECTS}"]}}
    hooks = {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": hook}]}]} if hook else {}
    return {"autoCompactWindow": window, "permissions": {"allow": ["Bash"], "deny": denied}, "sandbox": sandbox, "hooks": hooks}


def walls(work, shown=(), kept=(), network=False):
    """The start of a command that then runs in `work`, seen at WORK. `shown` and `kept` are pairs of a path and the place where it is
    seen, read-only or not."""
    for program in ("bwrap", "socat"):
        if not shutil.which(program):
            sys.exit(f"{program} is not on PATH: without it nothing holds a session in")
    system = Path("/run/current-system")  # of NixOS, where the programs of the machine are
    shown = [*shown, *([(system.resolve(), system)] if system.exists() else [])]
    # What Nix has copied of anybody's sources: this repository too, whose trials hold what their sessions are not to read.
    copied = [each for each in Path("/nix/store").glob("*-source") if each.is_dir() and not each.is_symlink()]
    beside = [each for each in Path("/").iterdir() if each.name not in MACHINE and each.is_dir() and not each.is_symlink()]
    empty = [part for place in ("/tmp", "/var/tmp", "/run", HOME, *beside, *copied) for part in ("--tmpfs", place)]
    seen = [part for source, place in shown for part in ("--ro-bind", source, place)]
    written = [part for source, place in [(work, WORK), *kept] for part in ("--bind", source, place)]
    # What lies within WORK comes last, or WORK would cover it.
    return [str(part) for part in ("bwrap", "--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", *empty, *written, *seen,
                                   *([] if network else ["--unshare-net"]), "--unshare-pid", "--die-with-parent", "--chdir", WORK)]


def environment(first=()):
    """What a command finds behind the walls: nothing of the user's but their PATH, without the home, after the folders `first`."""
    path = [str(folder) for folder in first] + [each for each in os.environ["PATH"].split(":") if not each.startswith(str(HOME))]
    # A shell would otherwise read the PATH of the machine anew, as those of NixOS do unless they are told that this is done.
    return {"HOME": str(HOME), "PATH": ":".join(path), "SHELL": shutil.which("bash"), "__NIXOS_SET_ENVIRONMENT_DONE": "1",
            "LANG": "C.UTF-8", "TERM": "dumb",
            "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1", **{name: os.environ[name] for name in [WORKERS] if name in os.environ}}


def session(request, work, record, model=MODEL, shown=(), first=(), plan=None, turns=TURNS, dollars=DOLLARS, seconds=SECONDS, projects=None,
            resume=None, window="auto", hook=None, variables=None, tools=None, budget=None):
    """Runs one session to its end, with what a task needs besides: more to show, folders to put first on PATH, and where it is stopped. With a
    folder `projects`, what Claude Code writes down of the session is kept there, and a session that it holds goes on with `resume`, its
    identity. It is stopped at its turns and its seconds alone, or at a `budget` in dollars too, and its cost is that of the whole session, from
    its start. `window` and `hook` are those of `settings`; `variables`, more of the environment that its commands find; `tools`, the only ones
    that it has, none where this is empty."""
    program = Path(os.environ.get("CLAUDE_CODE_EXECPATH") or shutil.which("claude") or sys.exit("Claude Code is not on PATH")).resolve()
    quiet = {"CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1", "DISABLE_AUTOUPDATER": "1",
             "FORCE_PROMPT_CACHING_5M": "1"}  # a session of some minutes has no use for a cache of an hour, which costs more to write
    if projects:
        # No limit in dollars but a `budget`: Claude Code counts them from the session's start, and tells the agent at each turn how many are left.
        limits = [*(["--resume", resume] if resume else []), *(["--max-budget-usd", budget] if budget else [])]
    else:
        limits = ["--no-session-persistence", "--max-budget-usd", dollars]
        quiet["CLAUDE_CODE_DISABLE_AUTO_MEMORY"] = "1"
    if (excluded := Path(work, ".git", "info", "exclude")).exists():
        held = excluded.read_text()
        excluded.write_text(held + "".join(f"/{name}\n" for name in MASKS if f"/{name}\n" not in held))
    with tempfile.TemporaryDirectory(prefix="login-") as scratch, contextlib.ExitStack() as stack:
        login, api = HOME, {}
        if plan is not None:
            login = Path(scratch)
            (login / ".claude" / "projects").mkdir(parents=True)
            for name in ("a-secret", "projects-beside"):
                (login / ".claude" / name).write_text("nobody reads this\n")
            (login / ".claude.json").write_text("{}")
            api = {"ANTHROPIC_BASE_URL": stack.enter_context(standin.answering(plan, tools != "")), "ANTHROPIC_API_KEY": "none"}
        kept = [*((login / name, HOME / name) for name in (".claude", ".claude.json")), *([(projects, PROJECTS)] if projects else [])]
        asked = request.encode()
        by_stdin = len(asked) >= ARGUMENT
        command = [program, "-p", *([] if by_stdin else [request]), "--model", model, "--max-turns", turns, "--setting-sources", "project",
                   "--settings", json.dumps(settings(login, projects, window, hook)), "--strict-mcp-config", "--permission-mode", "acceptEdits",
                   "--permission-prompts", "none", *limits, *([] if tools is None else ["--tools", tools]), "--include-hook-events",
                   "--output-format", "stream-json", "--verbose"]
        whole = [*walls(work, [(program, program), *shown], kept, network=True), *map(str, command)]
        with Path(record).open("w") as said, Path(record).with_suffix(".err").open("w") as errors:
            try:
                subprocess.run(whole, env=environment(first) | quiet | api | (variables or {}), input=asked if by_stdin else b"", stdout=said,
                               stderr=errors, timeout=seconds, check=False)
            except subprocess.TimeoutExpired:  # what it wrote last may be half a line
                said.write(f"\n{json.dumps({'type': 'stopped', 'why': LATE})}\n")
    return read(record, dollars)


def events(record):
    """What a record holds: nothing, where the session was stopped before it began, or where its record has just been put under another name."""
    found, text = [], ""
    with contextlib.suppress(FileNotFoundError):
        text = Path(record).read_text()
    for line in text.split("\n"):
        with contextlib.suppress(json.JSONDecodeError):  # the last line of a session that was killed
            found.append(json.loads(line))
    return found


def answers(record):
    """What the tools of a session answered, in order."""
    blocks = [block for event in events(record) if event.get("type") == "user" for block in event["message"]["content"]]
    contents = [block["content"] for block in blocks if isinstance(block, dict) and block.get("type") == "tool_result"]
    return [content if isinstance(content, str) else "\n".join(part.get("text", "") for part in content) for content in contents]


def read(record, dollars=DOLLARS):
    """How a session ended, by its record: `ended` when the agent had done, `capped` at its turns or its dollars, and `cut` when a limit of
    the plan, an error or a kill stopped it, so that it says nothing of the agent. It was allowed so many `dollars`."""
    said = events(record)
    start = next((event for event in said if event.get("subtype") == "init"), {})
    # An agent that goes on, once a command that it had left running has ended, gives one more: its cost is of all, its turns and time are its own.
    ends = [event for event in said if event.get("type") == "result"]
    # The last of them is no end where the agent had gone on after it, or still waited for such a command, when something stopped the session.
    last = max((at for at, event in enumerate(said) if event.get("type") == "result"), default=-1)
    went_on = any(event.get("type") in ("assistant", "user", "stopped") or event.get("subtype") == "init" for event in said[last + 1:])
    end = ends[-1] if ends and not went_on else {}
    how = "cut"
    if end.get("subtype") in ("error_max_turns", "error_max_budget_usd"):
        how = "capped"
    elif end.get("subtype") == "success" and not end.get("is_error"):
        how = "ended"
    late = LATE if any(event.get("type") == "stopped" for event in said) else None
    # A guard of the service may take a session from the model that was asked. Another then goes on with it to its end.
    others = [event["fallback_model"] for event in said if event.get("subtype") == "model_refusal_fallback"]
    # A session without an end may have cost all that it was allowed.
    return {"how": how, "why": late or end.get("terminal_reason") or end.get("subtype") or "no end",
            "turns": sum(each.get("num_turns", 0) for each in ends), "dollars": end.get("total_cost_usd", dollars),
            "minutes": sum(each.get("duration_ms", 0) for each in ends) / 60000,
            "model": start.get("model"), "taken over by": others[-1] if others else None, "version": start.get("claude_code_version")}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("work", type=Path)
    parser.add_argument("record", type=Path)
    parser.add_argument("request")
    parser.add_argument("--model", default=MODEL)
    parser.add_argument("--plan", type=Path)
    given = parser.parse_args()
    steps = json.loads(given.plan.read_text()) if given.plan else None
    print(json.dumps(session(given.request, given.work.resolve(), given.record, given.model, plan=steps)))
