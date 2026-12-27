# Measured in public

What four-loops changes for a coding agent at work, and what a rework with it changed in a project, both on
[static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage), which anybody can clone. The results are told in
`docs/explanation/measured-on-a-public-project.md`. Here is how they are got, and how you get them again.

| File | What it is |
|---|---|
| `before-after/` | the project counted at two commits, without any paid session; it has a README of its own |
| `RULE.md` | what is asked, of whom, how it is judged, what decides, and what each result changes: written before the first counted session |
| `ground.py` | what the programs share: the closed sessions and the hidden cases |
| `copies.py`, `bare.patch`, `left-out.txt` | the three copies that are compared, and what is taken out of the project in all three |
| `prepare.py` | how the requests were got from authors who had never seen an entry |
| `words.toml` | the words that authors, builders and readers are given |
| `requests/` | each request, its hidden cases and an answer that passes them |
| `cases.py` | runs hidden cases on a build |
| `trial.py` | the sessions, the readers, the rule, the count |
| `results.tsv` | a line for each session: `python3 trials/public/trial.py count` gives every number from it |

Three files of the folder above are used too, `session.py`, `standin.py` and `bench.py`, and nothing else there.

## To repeat it

You need Linux, `nix`, `bwrap`, `socat`, and Claude Code, signed in; and about ... dollars. In a clone of four-loops:

```bash
git clone https://github.com/piotr-yuxuan/static-sql-lineage /var/tmp/ssl
```

