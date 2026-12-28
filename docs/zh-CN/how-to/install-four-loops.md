# 安装 four-loops

在 Linux 或 macOS 的机器上，一条命令便可装好 `four-loops`。若您的项目要[提出论断](state-a-claim.md)，由 Alloy 来检验，再用两条命令给它 Alloy。Nix 用不着，仓库也不必克隆。

```mermaid
flowchart TD
    machine{"什么机器？"}
    machine -->|"x86-64 上的 Linux，或 Apple 芯片上的 macOS"| binary["下载程序"]
    machine -->|"其他处理器"| source["用 Rust 编译"]
    binary --> claims{"您要提出论断吗？"}
    source --> claims
    claims -->|"否"| done["不必再装什么"]
    claims -->|"是"| alloy["给它 JDK 和 Alloy"]
```

## 获取程序

### 用 cargo

four-loops 已发布在 [crates.io](https://crates.io/crates/four-loops) 上。在使用 x86-64 处理器的 Linux 或 Apple 芯片的 macOS 上，可用 [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall) 下载现成的程序：

```sh
cargo binstall four-loops
```

或者自行编译，任何处理器都行，须有 Rust 1.99 或更高版本，以及一个 C 编译器：

```sh
cargo install --locked four-loops
```

两种办法都会在 `~/.cargo/bin` 里放一个文件；若您是用 rustup 安装 Rust 的，这个文件夹已在您的 `PATH` 里。

### 不用 cargo

每个[发布版本](https://github.com/piotr-yuxuan/four-loops/releases/latest)都为同样的两种机器备有现成的程序。在使用 x86-64 处理器的 Linux 上：

```sh
mkdir -p ~/.local/bin
curl -fsSL https://github.com/piotr-yuxuan/four-loops/releases/latest/download/four-loops-x86_64-unknown-linux-musl.tar.gz | tar -xz -C ~/.local/bin four-loops
```

在 Apple 芯片的 macOS 上：

```sh
mkdir -p ~/.local/bin
curl -fsSL https://github.com/piotr-yuxuan/four-loops/releases/latest/download/four-loops-aarch64-apple-darwin.tar.gz | tar -xz -C ~/.local/bin four-loops
```

程序只有一个文件，即 `~/.local/bin/four-loops`。它所在的文件夹须在您的 `PATH` 里，Claude Code 也到那里去找它。若您的 shell 找不到 `four-loops`，请把这一行添进 shell 的配置，再打开一个新终端：

```sh
export PATH="$HOME/.local/bin:$PATH"
```

在 Linux 上，程序是静态链接的，不依赖您的发行版的 C 库。在 macOS 上，请像上面那样在终端里下载：由浏览器下载的未签名程序，会遭系统拦下。Windows 没有程序可用，那个 crate 在那里也编译不了。

### 其他获取方式

- **`main` 上最新的提交**，在发布之前取用，须有 Rust 和 C 编译器，如上所述：

  ```sh
  cargo install --locked --git https://github.com/piotr-yuxuan/four-loops
  ```

- **用 [Nix](https://nixos.org)**，从克隆的仓库里安装。仓库的 shell 带有 Rust、JDK 和 Alloy，下一节便替您做好了：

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

  `make natives` 可以省去。它在 Linux 上为 Alloy 编译一个优化过的求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>，约需一分钟，每台机器只需一次；此后检验大型论断<sup>[📚](../lexicon.md#论断 "claim")</sup>，会快上好几倍（[让 Alloy 更快](speed-up-alloy.md)）。

  `make install` 会替换您的 `PATH` 里排在最前的 `four-loops`，若没有，便放进 `~/.cargo/bin`。它还把 Alloy、JDK 和那个求解器链接到 `~/.local/share/four-loops/`，使 Nix 不会把它们当作垃圾回收，然后检验一个新项目的论断。若您是照下一节给 four-loops 装上 Alloy 的，请先删去那个文件夹：不是 Nix 链接的东西，它不会替换。

## 要提出论断，就给它 Alloy

four-loops 拿项目的论断去问 Alloy，除此之外都用不着 Java。词语、词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>、墙<sup>[📚](../lexicon.md#墙 "wall")</sup>和钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>，没有它照样工作。若您要的只是这些，请直接[看看它是否可用](#看看它是否可用)。

1. 备好 17 或更高版本的 JDK。若 `javac -version` 说不出这样的版本，请安装，例如在 Ubuntu 上用 `sudo apt install openjdk-21-jdk-headless`，在 Debian 12 上用 `sudo apt install openjdk-17-jdk-headless`，在 macOS 上用 `brew install --cask temurin`。只有 Java 而没有 `javac`，是不行的。

2. 把 Alloy 6.2（21 MB）下载到 four-loops 会去找它的地方：

   ```sh
   curl -fsSL --create-dirs -o ~/.local/share/four-loops/alloy/share/alloy/alloy6.jar https://github.com/AlloyTools/org.alloytools.alloy/releases/download/v6.2.0/org.alloytools.alloy.dist.jar
   ```

3. 把您的 JDK 链接到它旁边：

   ```sh
   ln -sfn "$(javac -J-XshowSettings:properties -version 2>&1 | sed -n 's/^ *java.home = //p')" ~/.local/share/four-loops/jdk
   ```

若要确认第二步下载的文件无误，请将其指纹<sup>[📚](../lexicon.md#指纹 "digest")</sup>与 `6b8c1cb5bc93bedfc7c61435c4e1ab6e688a242dc702a394628d9a9801edb78d` 比对；在 Linux 上用 `sha256sum` 取得指纹，在 macOS 上用 `shasum -a 256`。

环境变量先于这两处：若设了 `JAVA_HOME`，它必须指向 17 或更高版本的 JDK，第三步便可省去。[环境](../reference/environment.md)列出了每个变量，其中有一个用来指定另一份 Alloy。

## 看看它是否可用

```console
$ four-loops --version
four-loops 0.2.0
```

若您给了它 Alloy，请在一个单独的文件夹里，让它检查<sup>[📚](../lexicon.md#检查 "check")</sup>一个新项目的示例：

```console
$ cd "$(mktemp -d)"
$ four-loops init rust
$ four-loops check
...
claims: 14 of 14 checks passed in ...
...
```

若最后一条命令说论断是 `undecided`（未决），它会指出没有找到什么，是 Alloy 的 jar 还是 JDK。它若建议 `make install`，那是对克隆的仓库说的，请改做上文给出那样东西的那一步。

## 接下来，给它一个项目

若想先拿一个示例学起，请跟着教程做：[一个新的 Python 项目](../tutorials/a-new-project-in-python.md)，或[一个已有的 Rust 项目](../tutorials/an-existing-project-in-rust.md)。

若是您自己的项目，请到它的根目录，或将要作为根目录的文件夹，并指明语言，`rust`、`python` 或 `clojure`：

```console
$ cd ~/groceries
$ four-loops init rust
```

项目可以是新的，也可以有多年的代码：`init` 不取代任何文件。它逐一说明每个文件怎样了，再说明还有什么留给您做。[模板](../reference/template.md)列出了这些文件，其中的设置会在 Claude Code 里装上[钩子](../reference/hook.md)，有了它，概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的含义便只有您能改动。

然后在那个文件夹里启动 Claude Code，请它使用技能 `concept-design`，它会带您[找出项目的概念](find-a-projects-concepts.md)。

若您只要项目的词语，不要 four-loops 的其他部分，请改看[只用词语](take-the-words-alone.md)。

## 更新或卸载

要更新，请再次运行您当初获取程序的那条命令；若是克隆的仓库，先运行 `git pull`，再运行 `make install`。然后在每个项目里[更新 `init` 给出的内容](update-what-init-gave.md)。

要卸载，请删去程序，以及存放 Alloy 和判定的两个文件夹：

```sh
rm "$(command -v four-loops)"
rm -rf ~/.local/share/four-loops ~/.cache/four-loops
```

若是用 cargo 安装的，请用 `cargo uninstall four-loops` 代替第一行。

<!-- translates 0eebdd9ee047c47d0ef3d9a785f91cd2e5c95d57 -->
