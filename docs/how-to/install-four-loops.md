# Install four-loops

One command puts `four-loops` on a machine that runs Linux or macOS. If your project is to [state claims](state-a-claim.md),
which Alloy checks, two more commands give it Alloy. You need neither Nix nor a clone of the repository.

```mermaid
flowchart TD
    machine{"Which machine?"}
    machine -->|"Linux on x86-64, or macOS on Apple silicon"| binary["Fetch the program"]
    machine -->|"another processor"| source["Build it with Rust"]
    binary --> claims{"Will you state claims?"}
    source --> claims
    claims -->|"no"| done["Nothing more to install"]
    claims -->|"yes"| alloy["Give it a JDK and Alloy"]
```

## Get the program

### With cargo

four-loops is on [crates.io](https://crates.io/crates/four-loops). With [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall), fetch
the program ready made, on Linux with an x86-64 processor or on macOS with Apple silicon:

```sh
cargo binstall four-loops
```

Or build it, on any processor, with Rust 1.99 or later and a C compiler:

```sh
cargo install --locked four-loops
```

Either puts one file in `~/.cargo/bin`, which is on your `PATH` if you installed Rust with rustup.

### Without cargo

Each [release](https://github.com/piotr-yuxuan/four-loops/releases/latest) has the program ready made for the same two machines. On Linux, with an x86-64
processor:

```sh
mkdir -p ~/.local/bin
curl -fsSL https://github.com/piotr-yuxuan/four-loops/releases/latest/download/four-loops-x86_64-unknown-linux-musl.tar.gz | tar -xz -C ~/.local/bin four-loops
```

On macOS, with Apple silicon:

```sh
mkdir -p ~/.local/bin
curl -fsSL https://github.com/piotr-yuxuan/four-loops/releases/latest/download/four-loops-aarch64-apple-darwin.tar.gz | tar -xz -C ~/.local/bin four-loops
```

The program is one file, `~/.local/bin/four-loops`. Its folder must be on your `PATH`, where Claude Code looks for it too. If your
shell does not find `four-loops`, add this line to your shell's configuration, then open a new terminal:

```sh
export PATH="$HOME/.local/bin:$PATH"
```

On Linux the program is static, so that it does not depend on the C library of your distribution. On macOS, fetch it in a terminal,
as above: the system blocks an unsigned program that a browser has downloaded. There is no program for Windows, and the crate does not
build there.

### Other ways to get it

- **The last commit of `main`**, before it is released, with Rust and a C compiler as above:

  ```sh
  cargo install --locked --git https://github.com/piotr-yuxuan/four-loops
  ```

- **With [Nix](https://nixos.org)**, from a clone. The repository's shell brings Rust, a JDK and Alloy, so that the next section
  is done for you:

  ```console
  $ git clone https://github.com/piotr-yuxuan/four-loops
  $ cd four-loops
  $ nix develop
  $ make natives
  $ make install
  ...
  linked: /home/me/.local/share/four-loops
  checked without a development shell: claims: 14 of 14 checks passed in 427 ms, minisat with optimised natives, ...
  ```

  `make natives` may be left out. It builds an optimised solver for Alloy, on Linux, in about a minute, once for each machine; a
  check of large claims is then several times faster ([speed up Alloy](speed-up-alloy.md)).

  `make install` replaces the `four-loops` that is first on your `PATH`, or else puts it in `~/.cargo/bin`. It also links Alloy, a
  JDK and that solver in `~/.local/share/four-loops/`, where Nix does not collect them as garbage, then checks the claims of a new
  project. If you gave four-loops its Alloy by the next section, remove that folder first: Nix does not replace what it did not
  link.

## Give it Alloy, if you will state claims

four-loops asks Alloy about the claims of a project, and needs Java for nothing else. The words, the page, the walls and the hook
do without. If they are all that you want, go on to [see that it works](#see-that-it-works).

1. Have a JDK of version 17 or later. If `javac -version` does not name one, install it, for instance with `sudo apt install
   openjdk-21-jdk-headless` on Ubuntu, `sudo apt install openjdk-17-jdk-headless` on Debian 12, or `brew install --cask temurin`
   on macOS. Java alone, without `javac`, does not do.

2. Fetch Alloy 6.2, of 21 MB, to the place where four-loops looks for it:

   ```sh
   curl -fsSL --create-dirs -o ~/.local/share/four-loops/alloy/share/alloy/alloy6.jar https://github.com/AlloyTools/org.alloytools.alloy/releases/download/v6.2.0/org.alloytools.alloy.dist.jar
   ```

3. Link your JDK beside it:

   ```sh
   ln -sfn "$(javac -J-XshowSettings:properties -version 2>&1 | sed -n 's/^ *java.home = //p')" ~/.local/share/four-loops/jdk
   ```

To be sure of the file that the second step fetched, compare its digest, which `sha256sum` gives on Linux and `shasum -a 256` on
macOS, with `6b8c1cb5bc93bedfc7c61435c4e1ab6e688a242dc702a394628d9a9801edb78d`.

A variable comes before these two places: where `JAVA_HOME` is set, it must name a JDK of version 17 or later, and the third step
may be left out. [Environment](../reference/environment.md) lists every variable, among them the one that names another Alloy.

## See that it works

```console
$ four-loops --version
four-loops 0.2.0
```

If you gave it Alloy, have it check the example of a new project, in a folder of its own:

```console
$ cd "$(mktemp -d)"
$ four-loops init rust
$ four-loops check
...
claims: 14 of 14 checks passed in ...
...
```

If the last command says that the claims are `undecided`, it names what it did not find, the jar of Alloy or a JDK. Where it
suggests `make install`, which is for a clone, do the step above that gives it.

## Next, give it a project

To learn it on an example first, follow a tutorial: [a new project in
Python](../tutorials/a-new-project-in-python.md) or [an existing project in
Rust](../tutorials/an-existing-project-in-rust.md).

For a project of your own, go to the folder that is, or will be, its root, and name its language, `rust`, `python` or `clojure`:

```console
$ cd ~/groceries
$ four-loops init rust
```

The project may be new or have years of code: `init` replaces no file. It says what became of each one, then what is
left for you to do. [The template](../reference/template.md) lists the files, among them the settings that install
[the hook](../reference/hook.md) in Claude Code, by which only you change the meaning of a concept.

Then start Claude Code in that folder and ask for the skill `concept-design`, which leads you to [the project's own
concepts](find-a-projects-concepts.md).

If you want the project's words and nothing else of four-loops, [take the words alone](take-the-words-alone.md) instead.

## Update it, or remove it

To update it, run again the command by which you got the program; in a
clone, run `git pull`, then `make install`. Then [update what `init` gave](update-what-init-gave.md) each project.

To remove it, delete the program, and the two folders that hold Alloy and the verdicts:

```sh
rm "$(command -v four-loops)"
rm -rf ~/.local/share/four-loops ~/.cache/four-loops
```

If cargo installed it, run `cargo uninstall four-loops` in place of the first line.
