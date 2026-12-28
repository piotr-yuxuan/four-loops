# Measured in public

The folder [`kb-mcp/`](kb-mcp/README.md) counts a program before and after it was written again, and has a guide of its own. All the rest is what four-loops changes for a coding agent at work, and what a rework with it changed in a project, both on
[static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage), which anybody can clone. [What came of it](RESULTS.md) tells every result,
and `docs/why/measured-on-a-public-project.md` the same in short. Here is how the results are got, and how you get them again.

| File | What it is |
|---|---|
| `kb-mcp/` | another project, counted at two versions; it has a README of its own |
| `before-after/` | the project counted at three commits, without any paid session; it has a README of its own |
| `RESULTS.md` | what came of both, whole: each table, and what the trial does not show |
| `RULE.md` | what is asked, of whom, how it is judged, what decides, and what each result changes: written before the first counted session |
| `session.py`, `standin.py` | one session of Claude Code behind two walls, and what plays the model for nothing |
| `ground.py` | what the programs share: the closed sessions and the hidden cases |
| `copies.py`, `bare.patch`, `left-out.txt` | the three copies that are compared, and what is taken out of the project in all three |
| `prepare.py` | how the requests were got from authors who had never seen an entry |
| `words.toml` | the words that authors, builders and readers are given |
| `requests/` | each request, its hidden cases and an answer that passes them |
| `cases.py` | runs hidden cases on a build |
| `trial.py` | the sessions, the readers, the rule, the count |
| `results.tsv` | a line of counts for each session, whose own records are not kept here: `python3 evals/trial.py count` gives every number from it |
| `readings.tsv` | what each reader said of each change, and why |

`RULE.md` names `session.py` by the folder where it lay when the rule was written, `trials/`. It also holds the sentences that had been planned for the README of four-loops, one for each result. What that README
says is for its owner to decide, and may be told otherwise. The rule, and what it says of the counts, stand as they were written.

## To repeat it

It takes Linux, Nix, `bwrap`, `socat` and Claude Code, signed in. All that is asked of a model costs money: 247 dollars at public prices for the whole trial, of which 177 were for the 159 counted sessions, 16 for the
readers, 51 for the requests, and 3 for the pilot and for trying the readers.

The sessions ran in Claude Code 2.1.354, and the tool was four-loops as the commit *Merge plan 093, the words alone* left it. Another version of either measures another thing.

Begin at the root of a clone of four-loops. Its own shell builds the tool and names Alloy; that of static-sql-lineage gives cargo to the copies. The
trial's folder needs a dull name, such as `/var/tmp/k3`, since a session can see it:

```bash
git worktree add --detach /var/tmp/four-loops-then "$(git log -1 --format=%H --grep='^Merge plan 093, the words alone$')"
(cd /var/tmp/four-loops-then && nix develop -c cargo build --release --locked --target-dir /var/tmp/four-loops-built)
git clone https://github.com/piotr-yuxuan/static-sql-lineage /var/tmp/ssl
git -C /var/tmp/ssl worktree add --detach /var/tmp/ssl-then f4e5abb
eval "$(nix develop -c env | grep -E '^(FOUR_LOOPS_ALLOY|JAVA_HOME)' | sed 's/^/export /')"
nix develop /var/tmp/ssl-then -c python3 evals/copies.py make /var/tmp/k3 /var/tmp/ssl /var/tmp/four-loops-built/release/four-loops
```

The last command ends by saying that the three copies differ by what they should alone. Then try the instrument for nothing: a stand-in plays the kept answer
of a request in the three ways, whose cases must pass.

```bash
nix develop /var/tmp/ssl-then -c python3 evals/trial.py dry /var/tmp/k3 13-graph-for-one-relation
```

The next two are paid. The first plays the sessions until the clock says 23:59, and goes on from there if you give it again. The second has the changes read, once all is played:

```bash
nix develop /var/tmp/ssl-then -c python3 evals/trial.py run /var/tmp/k3 23:59
nix develop /var/tmp/ssl-then -c python3 evals/trial.py read /var/tmp/k3
```

Last, `results` writes `results.tsv` anew, over the counts that are kept here, and `count` says what the rule makes of them:

```bash
nix develop /var/tmp/ssl-then -c python3 evals/trial.py results /var/tmp/k3
python3 evals/trial.py count
```

`count` alone needs nothing but Python: it gives every number of the page from the counts that are kept here.

To ask for requests of your own, empty `requests/` and give the six commands of `prepare.py`, in the order in which its head lists them. After its last one, read
`stood` in each `about.json`: a builder may tell there of its own answer, which the readers should not see. Five phrases were taken out so.
