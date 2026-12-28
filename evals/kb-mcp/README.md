# kb-mcp, before and after it was written again

[kb-mcp](https://github.com/piotr-yuxuan/kb-mcp) copies what one person can read at work to their own machine,
searches it, and quotes it to coding agents. Version 0.1.27, of 23 December 2026, is the program as agents had
written it in two months. Version 0.2.1, of 26 December, was written again from seven concepts with four-loops.
Here the two are measured. [Written again from seven ideas](../../docs/why/written-again-from-seven-ideas.md)
tells the story.

## What was found

| | 0.1.27 | 0.2.1 | Table |
|---|---|---|---|
| Lines of Python in `src/`, and files | 24,708 in 134 | 7,253 in 43 | `counts.tsv` |
| The same, without the features let go | 13,007 to 16,407 lines | 7,253 | `like-for-like.tsv`, `gone.tsv` |
| Types; functions; functions over 60 lines | 260; 941; 36 | 61; 406; 2 | `counts.tsv` |
| Settings; options and arguments; dependencies to run | 28; 190; 20 | 7; 76; 10 | `counts.tsv` |
| Share of the expected words in the first answer, 144 questions, by words alone | 37% | 64%, or 49% once cut to the old length | `answers.tsv` |
| Of 22 ideas that once had a second place and still arise, those decided in one place | 4 | 13 | `ideas.tsv` |
| A refresh with nothing new; a first one | 0.59 s; 1.97 s | 0.27 s; 0.43 s | `times.tsv` |
| `--help` | 0.07 s | 0.23 s | `times.tsv` |
| A question to the running server | 9 ms | 10 ms | `times.tsv` |

`history.tsv` has the size at each version and after each plan of the chain that, from 23 to 30 November, tried to
bring the source down to 12,000 lines with every feature kept: 27,627 lines became 23,908.

## How exact it is

- **The features let go** were read from the code by one reader and written down in `gone.tsv`, line by line. What
  is *gone*, nobody can do with 0.2.1; what is *in doubt*, 0.2.1 serves in another way. The range is the old size
  without the first, then without both.
- **The questions** are of an invented company, which kb-mcp has in its `sandbox/`: 39 on conversations and notes,
  105 on a wiki and its issues. They are older than 0.2.1. No model was asked, and the wiki was a stand-in that
  gives both versions the same pages. The new one was better on 43 questions and worse on 2. Its answers are about
  twice as long; cut to the length of the old ones, `new_cut`, they were better on 27 and worse on 11.
- **The ideas** are 38, listed before 0.2.1 was read: each had been given a second place at some time. 16 went with
  their feature and count for nothing. Another reader may count one place more or fewer; `note` says where.
- **The times** are medians of 24 runs in turn, on 34 documents. They say little of a large copy.
- **Nothing here says what four-loops did** by itself. The program was written again once, with a shorter list of
  features, by agents who had the lessons of the old one.

## How to get each table again

With a clone of each version, `old` and `new`, in which `uv sync` has run:

```sh
new/.venv/bin/python -B counts.py 0.1.27=old 0.2.1=new > counts.tsv
new/.venv/bin/python -B history.py old > history.tsv
new/.venv/bin/python -B like_for_like.py old new gone.tsv > like-for-like.tsv
new/.venv/bin/python answers.py old new scratch-answers
new/.venv/bin/python times.py old new scratch-times
python3 paired.py
```

`answers.py` and `times.py` write their table beside themselves, the first in some minutes. `ideas.tsv` and
`gone.tsv` have no program: each line names the place to read.
