# Release a version

This guide is for whoever keeps four-loops. It publishes a version on GitHub and on crates.io, from where [the install
guide](install-four-loops.md) has everybody take the program. four-loops is written in a private repository: you raise the version and push
`main` there. Each Monday an export brings that `main` to the public repository as one commit, with a tag where the version is new. One
workflow, **CI/CD**, in `.github/workflows/ci-cd.yml`, then makes the release on GitHub. Last, you publish the crate.

## Raise the version

1. Write the new version, such as `0.3.0`, in `Cargo.toml`, and in the install guide under *See that it works*. A test compares the
   two.

2. Have cargo write it in `Cargo.lock`, then run the checks:

   ```console
   $ nix develop
   $ cargo update --workspace
   $ make check
   ```

3. Catch up the translations. `make book` names each page that has changed since it was translated, with the command that shows the change;
   until then, the book tells its readers so.

4. Commit all of it, and push `main` to the private repository.

Once the export has come, and the run that it starts has ended, [the releases](https://github.com/piotr-yuxuan/four-loops/releases) show the
new version, on the tag of the same name. Its notes link to the changes since the release before.

A version is released once, on the commit that bears its tag, and that tag never moves. When a check fails on that commit, nothing is
released and the number is lost: mend the fault, and raise the version again. It should be rare, since the export takes only a commit whose
checks have passed in the private repository.

## Publish the crate

Do it once the release is on GitHub, since `cargo binstall` takes the program from there.

1. Take a clean clone of the public repository, at the release, since the crate keeps the hash of the commit that it was made from.
   The shell brings Rust, and the build also needs the C compiler of your machine:

   ```console
   $ git clone --branch 0.3.0 https://github.com/piotr-yuxuan/four-loops four-loops-0.3.0
   $ cd four-loops-0.3.0
   $ nix develop
   ```

2. Log in, the first time, with a token from [your account on crates.io](https://crates.io/settings/tokens):

   ```console
   $ cargo login
   ```

3. Read the list of what the crate holds. It has the sources and what they embed, as `include` says in `Cargo.toml`, and no page of `docs/`:

   ```console
   $ cargo package --list
   ```

4. Publish it. Cargo first builds the program from the crate alone:

   ```console
   $ cargo publish --locked
   ```

**A version on crates.io stays there for good.** `cargo yank --version 0.3.0 four-loops` keeps new projects from taking one that is
wrong, and deletes nothing.

## Publish the first version

GitHub starts no run when a private repository becomes public. So the first release waits for a run that you start by hand:

1. While the public repository is not public yet, push its first `main`, with the tag of its version, and wait until the run is green on Linux
   and on macOS. It publishes nothing.
2. Make the repository public.
3. Turn GitHub Pages on, once for all: open **Settings**, **Pages**, and choose **GitHub Actions** as the source. From the next run on, each
   push to `main` that passes puts the documentation, as a book, at <https://piotr-yuxuan.github.io/four-loops/>.
4. Open **Actions**, **CI/CD**, **Run workflow**, on `main`. Or, in a terminal:

   ```console
   $ gh workflow run ci-cd.yml --ref main
   ```

5. Once the release is there, [publish the crate](#publish-the-crate).
6. Follow the install guide, with cargo and without, on a machine with Linux and on one with macOS.

## Know what a push starts

| Job | What it does | When |
|---|---|---|
| `check` | `make check` in `nix develop`, on Linux and on macOS | at each push to any branch, and for a pull request from a fork |
| `build` | the program for Linux and for macOS, and the crate, from which cargo builds the program again; each program then follows the install guide, and checks the claims of a new project | likewise |
| `book` | the documentation as a book in four languages, by `make book`, which refuses a broken link and a page that the book does not list | likewise |
| `release` | the release, with both archives, where the commit bears the tag of its version | on `main` of the public repository, once `check` and `build` have passed |
| `pages` | the book on GitHub Pages | on `main` of the public repository, once `check` and `book` have passed |

- **The runs of the private repository are paid for.** GitHub takes them from the usage that your account includes. In
  December 2026 [a minute costs](https://docs.github.com/en/billing/reference/actions-runner-pricing) 0.006 dollars on Linux and 0.062
  on macOS. Runs of a public repository are free.
- **A fork publishes nothing**, and neither does a pull request.
- **A second push to `main` waits for the first run to end**, so that no release is cut short.

## When a run fails

| What you see | What to do |
|---|---|
| `check` or `build` failed | Mend it, and nothing was released. If the commit bore the tag of its version, raise the version too: that number is lost. |
| `check` failed on a test of `tests/claims.rs`, and passed before | Run the failed job again: some of these tests give Alloy one second, which a busy machine of GitHub's may exceed. |
| `release` or `pages` failed because GitHub did not answer | Run the failed job again, in the page of the run. |
| `book` failed | Mend the link or the list that it names, and wait for the next export. The release does not wait for it, and the former book stays in place. |
| `pages` failed, and Pages is not turned on | Turn it on, then start a new run, both as [for the first version](#publish-the-first-version). |
| `release` says that the tag is not on this commit | Nothing, unless you meant to release: then raise the version. A tag keeps its version even after its release is deleted. |
| The program that was released is wrong | Mend it, and release a higher version. Leave the wrong one there, marked as a pre-release, so that `latest` leads elsewhere, and yank its crate. |
