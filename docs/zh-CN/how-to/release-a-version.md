# 发布版本

本指南写给维护 four-loops 的人。它在 GitHub 和 crates.io 上发布一个版本，[安装指南](install-four-loops.md)让大家都从那里取得程序。您提升版本号，并推送 `main`。`.github/workflows/ci-cd.yml` 中有一个工作流，**CI/CD**，由它在 GitHub 上作出发布，且仅在仓库公开时如此。然后，由您发布 crate。

## 提升版本号

1. 把新的版本号，例如 `0.3.0`，写入 `Cargo.toml`，以及安装指南的 *See that it works*（看看它是否可用）一节。有一个测试会比较这两处。

2. 让 cargo 把它写入 `Cargo.lock`，然后运行各项检查<sup>[📚](../lexicon.md#检查 "check")</sup>：

   ```console
   $ nix develop
   $ cargo update --workspace
   $ make check
   ```

3. 补齐译文。`make book` 会指名自翻译以来有了改动的每个页面，并附上显示该改动的命令；补齐之前，书会把此事告诉读者。

4. 全部提交，并推送 `main`。

运行结束之后，[发布页面](https://github.com/piotr-yuxuan/four-loops/releases)会显示新版本，并有一个同名的标签，位于您所推送的提交上。其说明附有链接，指向自前一次发布以来的改动。

一个版本只发布一次。只要 `main` 上的版本已有标签，推送便不发布任何东西。版本若尚无标签，例如因为某项检查失败，则由下一次通过的推送来发布，不论那次推送改动了什么。

## 发布 crate

等发布已在 GitHub 上之后再做，因为 `cargo binstall` 从那里取得程序。

1. 取公开仓库的一份干净的克隆，停在这次发布上，因为 crate 会保存它所由来的提交的哈希值。shell 会带来 Rust，构建还需要您机器上的 C 编译器：

   ```console
   $ git clone --branch 0.3.0 https://github.com/piotr-yuxuan/four-loops four-loops-0.3.0
   $ cd four-loops-0.3.0
   $ nix develop
   ```

2. 第一次须登录，所用的令牌取自[您在 crates.io 的账户](https://crates.io/settings/tokens)：

   ```console
   $ cargo login
   ```

3. 读一遍 crate 所含内容的清单。其中有源文件以及它们所嵌入的内容，如 `Cargo.toml` 里的 `include` 所述，而没有 `docs/` 的任何页面：

   ```console
   $ cargo package --list
   ```

4. 发布它。cargo 会先单凭 crate 构建程序：

   ```console
   $ cargo publish --locked
   ```

**crates.io 上的版本永远留在那里**。`cargo yank --version 0.3.0 four-loops` 使新项目不会取用有错的版本，但不删除任何东西。

## 发布第一个版本

私有仓库转为公开时，GitHub 不启动任何运行。因此，第一次发布要等到下一次对 `main` 的推送，或等到您手动启动的一次运行：

1. 趁仓库仍为私有，推送 `main`，并等到运行在 Linux 和 macOS 上都变绿。它不发布任何东西。
2. 把仓库设为公开。
3. 开启 GitHub Pages，一次即可：打开 **Settings**、**Pages**，选择 **GitHub Actions** 作为来源。从下一次运行起，对 `main` 的每次推送，只要通过，都会把文档作为一本书放到 <https://piotr-yuxuan.github.io/four-loops/>。
4. 依次打开 **Actions**、**CI/CD**、**Run workflow**，选 `main`。或者，在终端里：

   ```console
   $ gh workflow run ci-cd.yml --ref main
   ```

5. 等发布已在那里，便[发布 crate](#发布-crate)。
6. 照安装指南做一遍，用 cargo 和不用 cargo 都做，在一台 Linux 机器上，也在一台 macOS 机器上。

## 了解推送会启动什么

| 作业 | 做什么 | 何时 |
|---|---|---|
| `check` | 在 `nix develop` 中运行 `make check`，在 Linux 上和 macOS 上 | 每次推送到任何分支时，以及遇到来自复刻的拉取请求时 |
| `build` | Linux 和 macOS 的程序，以及 crate，cargo 再由 crate 构建一次程序；然后每个程序都照安装指南做一遍，并检验一个新项目的论断 | 同上 |
| `book` | 用 `make book` 把文档做成一本四种语言的书；链接若断，或书中未列出某个页面，它便拒绝 | 同上 |
| `release` | 版本没有标签时，作出发布，附上两个归档 | 在公开仓库的 `main` 上，`check` 和 `build` 通过之后 |
| `pages` | GitHub Pages 上的书 | 在公开仓库的 `main` 上，`check` 和 `book` 通过之后 |

- **仓库为私有时，其运行是要付费的**。GitHub 从您的账户所包含的用量中扣除。2026 年 12 月，[一分钟的费用](https://docs.github.com/en/billing/reference/actions-runner-pricing)在 Linux 上为 0.006 美元，在 macOS 上为 0.062 美元。公开仓库的运行免费。
- **复刻不发布任何东西**，拉取请求也不发布。
- **对 `main` 的第二次推送，会等第一次的运行结束**，因此没有哪次发布会中途截断。

## 运行失败时

| 您看到什么 | 该做什么 |
|---|---|
| `check` 或 `build` 失败 | 修复它，再次推送：什么也没有发布，这个版本号仍可使用。 |
| `check` 在 `tests/claims.rs` 的某个测试上失败，而此前是通过的 | 重新运行失败的作业：这些测试中有几个只给 Alloy 一秒，GitHub 的机器若繁忙，便可能超出。 |
| `release` 或 `pages` 因 GitHub 没有应答而失败 | 在该次运行的页面上，重新运行失败的作业。 |
| `book` 失败 | 修复它所指名的链接或清单，再次推送。发布不等它，原来的书也留在原处。 |
| `pages` 失败，而 Pages 没有开启 | 开启它，然后启动一次新的运行，两者都[如第一个版本那样](#发布第一个版本)。 |
| `release` 说该版本已有标签 | 提升版本号。标签即使在其发布删除之后，仍占着它的版本号。 |
| 所发布的程序有错 | 修复它，并发布一个更高的版本。让有错的那个留在那里，标为预发布，使 `latest` 通向别处，并 yank 它的 crate。 |

<!-- translates dd56fbeec9642754414b792534bf11b689dd4e74 -->
