# 发布版本

本指南写给维护 four-loops 的人，讲怎样在 GitHub 和 crates.io 上发布一个版本；[安装指南](install-four-loops.md)让大家取程序，去的正是这两处。您提升版本号，推送 `main`，`.github/workflows/ci-cd.yml` 里的工作流 **CI/CD** 便在 GitHub 上发布，但仅限于仓库公开之时。其后，crate 由您来发布。

## 提升版本号

1. 把新版本号，例如 `0.3.0`，写入 `Cargo.toml`，也写入安装指南的 *See that it works*（看看装好了没有）一节。两处是否一致，有测试比对。

2. 让 cargo 把它写入 `Cargo.lock`，然后运行各项检查：

   ```console
   $ nix develop
   $ cargo update --workspace
   $ make check
   ```

3. 补齐译文。译后又有改动的页面，`make book` 会逐一指名，并附上查看改动的命令；补齐之前，书中会向读者说明。

4. 全部提交，并推送 `main`。

运行结束之后，[发布页面](https://github.com/piotr-yuxuan/four-loops/releases)上便有了新版本，同名的标签打在您推送的那次提交上。发布说明里有链接，可以查看自上一次发布以来的改动。

一个版本只发布一次。`main` 上的版本只要已有标签，推送便不会发布。若尚无标签，例如某项检查失败了，下一次推送只要通过，便会发布这个版本，不论那次改动了什么。

## 发布 crate

`cargo binstall` 从 GitHub 取程序，所以要等那边发布好了再做。

1. 把公开仓库干净地克隆一份，停在这次发布上，因为 crate 会记下自己出自哪次提交，存的是哈希值。Rust 由 shell 提供，构建还要用您机器上的 C 编译器：

   ```console
   $ git clone --branch 0.3.0 https://github.com/piotr-yuxuan/four-loops four-loops-0.3.0
   $ cd four-loops-0.3.0
   $ nix develop
   ```

2. 第一次须登录，令牌到[您的 crates.io 账户](https://crates.io/settings/tokens)里取：

   ```console
   $ cargo login
   ```

3. 读一遍清单，看 crate 里装了什么。照 `Cargo.toml` 里的 `include`，其中有源文件和源文件所嵌入的内容，`docs/` 的页面则一个也没有：

   ```console
   $ cargo package --list
   ```

4. 发布。cargo 会先单凭 crate 构建一次程序：

   ```console
   $ cargo publish --locked
   ```

**版本一上 crates.io，便永远留在那里**。`cargo yank --version 0.3.0 four-loops` 可免新项目取用有错的版本，却什么也不删。

## 发布第一个版本

私有仓库转为公开，GitHub 并不因此启动运行。所以第一次发布，要等下一次推送 `main`，或由您手动启动一次运行：

1. 趁仓库仍为私有，推送 `main`，等 Linux 和 macOS 上的运行都变绿。这时什么也不会发布。
2. 把仓库设为公开。
3. 开启 GitHub Pages，一次即可：打开 **Settings**、**Pages**，来源选 **GitHub Actions**。从下一次运行起，每次推送 `main`，只要通过，文档便会成书，放到 <https://piotr-yuxuan.github.io/four-loops/>。
4. 依次打开 **Actions**、**CI/CD**、**Run workflow**，选 `main`。也可以在终端里运行：

   ```console
   $ gh workflow run ci-cd.yml --ref main
   ```

5. 等 GitHub 上发布好了，再[发布 crate](#发布-crate)。
6. 在 Linux 机器和 macOS 机器上，各照安装指南做一遍，用 cargo 和不用 cargo 的装法都要试。

## 推送会启动什么

| 作业 | 做什么 | 何时 |
|---|---|---|
| `check` | 在 `nix develop` 中运行 `make check`，Linux 和 macOS 各一次 | 每次推送，不论推到哪个分支；复刻发来拉取请求时亦然 |
| `build` | 构建 Linux 和 macOS 的程序，也做出 crate，cargo 再由 crate 构建一次程序；然后每个程序都照安装指南走一遍，并检验一个新项目的论断 | 同上 |
| `book` | 用 `make book` 把文档做成一本四种语言的书；链接断了，或有页面未列入书中，便不通过 | 同上 |
| `release` | 版本若无标签，便发布，附上两个归档 | 在公开仓库的 `main` 上，`check` 和 `build` 通过之后 |
| `pages` | 把书放到 GitHub Pages 上 | 在公开仓库的 `main` 上，`check` 和 `book` 通过之后 |

- **仓库为私有时，运行要付费**。GitHub 从您账户所含的用量中扣除。2026 年 12 月，[每分钟的费用](https://docs.github.com/en/billing/reference/actions-runner-pricing)在 Linux 上为 0.006 美元，在 macOS 上为 0.062 美元。公开仓库的运行免费。
- **复刻不发布任何东西**，拉取请求也不发布。
- **第二次推送 `main`，要等第一次的运行结束**，所以发布不会中途截断。

## 运行失败时

| 您看到什么 | 该做什么 |
|---|---|
| `check` 或 `build` 失败 | 修好再推送：什么也没有发布，这个版本号还可以用。 |
| `check` 败在 `tests/claims.rs` 的某个测试上，先前却是通过的 | 重新运行失败的作业：其中有几个测试只给 Alloy 一秒，GitHub 的机器一忙，便可能超时。 |
| `release` 或 `pages` 因 GitHub 没有应答而失败 | 在该次运行的页面上，重新运行失败的作业。 |
| `book` 失败 | 照它指名的，修好链接或清单，再次推送。发布不等它，原来的书也还在。 |
| `pages` 失败，而 Pages 没有开启 | 先开启 Pages，再启动一次新的运行，两步都[照第一个版本的做法](#发布第一个版本)。 |
| `release` 说该版本已有标签 | 提升版本号。发布即使删了，标签仍占着那个版本号。 |
| 所发布的程序有错 | 修好程序，发布一个更高的版本。有错的那个留着不删，标为预发布，让 `latest` 指向别处，并 yank 它的 crate。 |

<!-- translates dd56fbeec9642754414b792534bf11b689dd4e74 -->
