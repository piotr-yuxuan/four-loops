# One project before and after it was laid out by concepts

`static-sql-lineage` is a public command-line tool in Rust. Here it is measured at three of its public
commits, called in every table:

- **before**: `600a372`, 23 December 2026, when it did not use `four-loops`;
- **after**: `f4e5abb`, 26 December 2026, laid out by five concepts with `four-loops`;
- **a day later**: `9b2b327`, 27 December 2026, version 0.1.30, `four-loops` still in the project.

## What was found

- **It grew, and its build takes more.** The code of `src/` went from 4,302 lines to 5,537, then 8,102, and
  that of the tests from 4,260 to 5,513, then 7,170. After, a release build of the crate alone takes 8%
  more CPU and 28% more memory than before, `cargo check` 10% more CPU, and the program is 1% larger. The time
  by the clock says nothing, on a machine that was busy with other work.
- **Of seven faults, three were gone after, and all seven a day later.** The four that stayed were wrong
  after in the same cases as before: the same command that answers in two ways, two about the steps of a
  `WITH`, and the message that lists the names of the dialects.
- **Ten ideas were decided in 32 places before, 24 after, 17 a day later.** After, one idea of the ten was
  decided in a single place; a day later four were, and a fifth no longer arose. Not each one went down:
  *which step of a `WITH` a name means*, behind three of the four faults that stayed, went from 5 places to 6
  before it came to 3, and *which statements count as writes* went from 2 to 3 on the last day.
- **Functions are shorter.** The longest had 116 lines before, 43 after, 79 a day later; the median one 11,
  8 and 7; and there were 240, 445 and 706 of them. clippy finds no function over a cognitive complexity of
  10 at any of the three: the project's own check forbids it, so that this measure tells nothing here.
- **The files and folders at the top of `src/` import each other less in circles.** Before, all fourteen
  were in one circle, but `main.rs` alone closed it, by a function for threads that two files took from it:
  without `main.rs` there were two circles, of seven and of three. After, one of two was left, `answer` with
  `engine`; a day later, another of two, `format` with `names`. Within the folders, files still import each
  other in circles, of six at most.
- **The commands answer sooner.** After, `lineage`, `trace` and `graph` took less CPU than before on each of
  the 13 inputs, 5% to 51% less. A request took less on 6 estates of 11, and more on 5, up to 37% more, with
  up to 2.9 times the memory: it is answered on several threads since, in less time on each but one.
- **One test of 508 failed before**: it compares the project's README with what the program prints, and
  the README had been edited by hand. All 591 passed after, and all 861 a day later.

## How to get each table again

From an empty folder, with git and Nix, `here` being the folder of this file:

```sh
here=<path to this folder>
git clone https://github.com/piotr-yuxuan/static-sql-lineage clone
for commit in 600a372 f4e5abb 9b2b327; do
    git -C clone worktree add --detach "$PWD/at-$commit" "$commit"
    (cd "at-$commit" && nix develop -c cargo build --release --locked --target-dir target)
    python3 "$here/faults.py" "at-$commit/target/release/static-sql-lineage" > "faults-$commit.tsv"
done
nix develop ./at-600a372 -c python3 "$here/counts.py" at-600a372 at-f4e5abb at-9b2b327 > counts.tsv
nix develop ./at-600a372 -c python3 "$here/times.py" at-600a372 at-f4e5abb 100 1000 > times.tsv
```

Without Nix, it takes Rust 1.99, clippy, tokei, make and Python 3.11 or later.

`ideas.tsv` has no program: each line names the places to read.

## What each table holds, and how exact it is

- **`faults-<commit>.tsv`**: seven faults, in 19 cases, with 9 controls that differ from a case by what
  should not matter. `faults.toml` holds the input, the command and the right answer of each, with the
  reason for that answer, which comes from what the SQL means or from the project's own documents. A case
  runs 20 times, or 200 where the answer changed from run to run. The command line changed between the
  second and the third commit, and the cases that need it give both forms.
- **`ideas.tsv`**: ten ideas that were decided in more than one place before, and the places that decide
  each at the three commits. A place is a function, a method or a constant that states the rule, or a part
  of it, by itself; one that asks another for the whole of it is none. One reader found them by reading,
  looked for each idea by what the code does and not by its name, then argued against each verdict once.
  Another reader may count one more or one fewer.
- **`counts.tsv`**: the last column says what counted each line. tokei, clippy and cargo are exact by
  their own rules. `counts.py` reads the tokens of the sources, comments and strings apart: its numbers of
  types and functions agree with a search by `grep` at each commit, and ten functions and the imports of
  twelve modules, taken from the first two, with a reading by eye. It expands no macro: four functions that a
  `macro_rules!` writes for two types count once, at each commit. clippy's cognitive complexity is not
  McCabe's, and it scores a closure apart from the function that holds it, so that a long function made of
  closures scores low. An import is a path in the code to another file of `src/`, in a `use` or not, tests
  apart.
- **`times.tsv`**: medians and quartiles of the first two commits, whose dependencies are the same to the
  last line of `Cargo.lock`; those of the third are not. The runs alternate between the two. The machine
  was shared, and its load is in the table: trust the ratios more than the seconds, and the CPU time more
  than the wall time. It was filled by two runs, the second for three of the four estates of 1,000 writes.
  Left out, for the time that they take: three shapes of estate at 1,000 writes, and the estates of 6,000
  that the project measures too. A peak of memory near 17 MiB is that of the program that measures.

## What this does not show

- **It is one project**, worked on for four days by agents with its owner.
- **No copy of it was tidied without `four-loops`**, so nothing here tells what the tool did from what any
  such days of tidying would have done.
- **The sessions that tidied it had been given a list of these very ideas and faults.** The tables do not
  show that the tool finds them. The work of the last day came after that list too.
- **The work was not only tidying**, by its history, which was read and not counted by a program. Up to the second commit, 32 of the 100 commits that touch the Rust of
  `src/` say in their message that they change an answer, 18 of these by a ruling of the owner. On the
  last day, the program's own walk of a query replaced the analysis of its engine, `polyglot-sql`, which
  went from 0.14.6 to 0.14.12, and commands and formats were taken out.
- **The ten ideas are those found at the first commit.** Nobody looked for others that the work began to
  decide twice.

So the tables show what changed, not what caused it.
