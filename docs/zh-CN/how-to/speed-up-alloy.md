# 给 Alloy 提速

照此做完，`four-loops check` 每逢请 Alloy 来试您的论断<sup>[📚](../lexicon.md#论断 "claim")</sup>，用时都会缩短。若改动论断之后检查<sup>[📚](../lexicon.md#检查 "check")</sup>变慢，或者它说 `undecided: a command passed its deadline`（未决：某条命令超过时限），便用得着本篇。论断若没有改动，检查只读缓存，以下种种一概用不着。

先要有一个能运行 `four-loops check` 的项目，并已备好 [Alloy 和 JDK](install-four-loops.md#要提出论断须装上-alloy)。若要构建求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>，还须有 Linux、nix、网络，以及一份 four-loops 的克隆。

## 测量现状

绕过缓存，重新运行 Alloy：

```console
$ four-loops check --fresh
...
claims: ... checks passed in ... ms, minisat with the jar's natives, ...
...
```

加上 `--fresh`，`claims:` 一行除了 Alloy 所用的毫秒数，还写明运行的是哪个求解器。先看求解器，再看您自己的论断慢在哪里：

```mermaid
flowchart TD
  S{"运行的是哪个求解器？"}
  S -->|"minisat with the jar's natives"| B["构建优化过的"]
  S -->|"sat4j"| L["原生的没有加载：帮它找到所需的库"]
  S -->|"minisat with optimised natives"| W{"时间花在哪里？"}
  W -->|"论断自带的命令"| O["缩小它自己的范围"]
  W -->|"推导的检验，试了两遍"| C["调低 confirm_scope"]
  W -->|"超过时限的命令"| T["延长时限"]
```

[Alloy 何以时快时慢](../why/why-alloy-is-slow-or-fast.md)列出了一个项目的论断在各个求解器上的用时。

## 构建优化过的原生求解器

jar 里的 MiniSat，编译时没有优化。这里要构建的还是它，只是经过了优化。

1. 在 four-loops 的克隆里构建一次：

   ```console
   $ make natives
   ...
   built: /home/me/.cache/four-loops/natives/ab4da58694ef9306
   ```

   再运行一次，会打印 `up to date`，什么也不构建。

2. 仍在这份克隆里，把求解器链接到已安装的 `four-loops` 旁边；此后不论在您机器的哪个文件夹里，`four-loops` 都能找到它，一个变量也不必设：

   ```console
   $ make install
   ...
   linked: /home/me/.local/share/four-loops
   checked without a development shell: claims: 14 of 14 checks passed in 427 ms, minisat with optimised natives, ...
   ```

   若就在这份克隆里使用，请重新进入 `nix develop`：它会把 `FOUR_LOOPS_ALLOY_NATIVE` 设为求解器所在的文件夹；若缺少与这份源代码相应的求解器，它会用一行说明。

3. 看看求解器加载了没有：再运行一次 `four-loops check --fresh`。`claims:` 一行写着 `minisat with optimised natives`，用时也降了下来。

缓存的键里含有求解器，所以换了求解器之后，第一次检查会运行 Alloy。

<details><summary>那一行仍写着 <code>sat4j</code></summary>

原生求解器没有加载，Alloy 便退用 SAT4J，那是它用 Java 写的求解器。原生求解器链接的，是 four-loops 所固定的 nixpkgs 里的 glibc 和 `libstdc++`：若用别的 JDK，如 NixOS 上的 Temurin，请把那个 `libstdc++` 所在的文件夹写入 `LD_LIBRARY_PATH`（[环境](../reference/environment.md)）。[设置](../reference/settings.md)里若有 `solver = "sat4j"`，便是点名要 SAT4J：请删掉。

</details>

<details><summary>构建到别的文件夹，或在 four-loops 之外使用</summary>

`make natives` 把求解器构建到您的缓存里，一份源代码对应一个文件夹；凡源代码相同的 four-loops 克隆和工作树，都共用这个文件夹，它在哪里，`scripts/build-native-solvers.sh --where` 会说。脚本一经改动，便另构建到一个专属的文件夹。

若要构建到别处，比如 CI 运行器上，请写明文件夹：`scripts/build-native-solvers.sh <folder>`，再自行把 `FOUR_LOOPS_ALLOY_NATIVE` 设为这个文件夹。

在 four-loops 之外运行的 Alloy，如 `alloy6 exec`，给它的 JVM 加上 `-Dalloy.native.lib.minisat=<folder>/libminisat.so`，也会加载这个求解器；所指的文件若不存在，则退回 jar 自带的那份，并不报错。

</details>

## 选定 scope 和 confirm_scope

两者都写在项目的 [`four-loops.toml`](../reference/settings.md) 里，归 `[claims]` 表：

```toml
[claims]
scope = 3
confirm_scope = 5
```

- **每项推导的检验<sup>[📚](../lexicon.md#检验 "check")</sup>，主要开销都在 `scope`**：它是每个签名的原子数。请保留默认值 3，除非某个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的论断要有更多原子，才看得出说的是什么。
- **`confirm_scope` 只在推导的检验将要失败时才花时间**：以 `scope` 运行而失败的检验，会以 `confirm_scope` 再运行一次，仍然失败才算失败。把它调低，最低到 `scope`，可以省下这段时间；只是有的失败，本可由更大的范围<sup>[📚](../lexicon.md#范围 "scope")</sup>驳倒，这样便可能照算失败。

设置一改，缓存便不命中：下一次检查会运行 Alloy。

## 为繁重的论断延长时限

每条命令原有 60 秒，可以多给一些：

```toml
[claims]
timeout = 180
```

超过 `timeout` 的命令便是未决：`check` 以状态 3 退出，除非它另外发现了错误；对该文件的判定也不保存。论断自带的 `check` 命令，必须穷尽范围才能通过；机器若慢若忙，如共用的 CI 运行器，最容易超时的便是它们。

## 缩小论断自身的范围

每条命令的范围，取仍足以检验其所言的最小值；哪个签名要用更大的范围，才单给它放大。设置里的 `scope` 管不到论断自带的命令：每条都在自己写明的范围内运行，如 `check Placed for 4`。

```alloy
check Placed for 3 but 5 Book
```

范围越小，试过的案例越少，所以论断在范围 3 内成立，分量不及在范围 4 内成立。

## 另请参阅

- [概念的论断](../reference/claims.md)：每项检验问的是什么。
- [Alloy 何以时快时慢](../why/why-alloy-is-slow-or-fast.md)：Alloy 6.2 为什么开箱便慢，four-loops 又为此做了什么。

<!-- translates fad214149133034c013cded9f172c67350253614 -->
