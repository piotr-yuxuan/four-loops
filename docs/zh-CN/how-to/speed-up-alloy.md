# 让 Alloy 更快

照这份指南做完，凡 `four-loops check` 要请 Alloy 来试您的论断<sup>[📚](../lexicon.md#论断 "claim")</sup>之处，用时都会缩短。改动论断之后检查<sup>[📚](../lexicon.md#检查 "check")</sup>变慢，或者它说 `undecided: a command passed its deadline`（未决：某条命令超过时限），您就用得着它。论断没有改动，检查读的是缓存，以下种种便一概用不着。

您需要一个能运行 `four-loops check` 的项目，并已备好 [Alloy 和 JDK](install-four-loops.md#要提出论断就给它-alloy)。构建求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>，则需要 four-loops 的一份克隆、Linux、nix 和网络。

## 测量现状

绕过缓存，重新运行 Alloy：

```console
$ four-loops check --fresh
...
claims: ... checks passed in ... ms, minisat with the jar's natives, ...
...
```

加上 `--fresh`，`claims:` 一行除了 Alloy 所用的毫秒数，还给出运行的是哪个求解器。先从求解器入手，再看您自己的论断里慢在哪里：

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

[Alloy 为什么慢，或快](../why/why-alloy-is-slow-or-fast.md)列出了一个项目的论断在各个求解器上的用时。

## 构建优化过的原生求解器

jar 里的 MiniSat，编译时没有优化。这样构建出来的仍是同一个，只是经过了优化。

1. 在 four-loops 的一份克隆里，构建一次：

   ```console
   $ make natives
   ...
   built: /home/me/.cache/four-loops/natives/ab4da58694ef9306
   ```

   再运行一次，会打印 `up to date`，什么也不构建。

2. 在同一份克隆里，把它链接到已安装的 `four-loops` 旁边；此后不论在您机器的哪个文件夹里，后者都能找到它，一个变量也不必设：

   ```console
   $ make install
   ...
   linked: /home/me/.local/share/four-loops
   checked without a development shell: claims: 14 of 14 checks passed in 427 ms, minisat with optimised natives, ...
   ```

   在克隆自身里，请重新进入 `nix develop`：它把 `FOUR_LOOPS_ALLOY_NATIVE` 设为求解器所在的文件夹；与克隆的源代码相应的求解器若缺失，它会用一行说明。

3. 确认它已加载：再运行一次 `four-loops check --fresh`。`claims:` 一行写着 `minisat with optimised natives`，用时也降了下来。

求解器是缓存的键的一部分，所以换了求解器之后，第一次检查会运行 Alloy。

<details><summary>那一行仍写着 <code>sat4j</code></summary>

原生求解器没有加载，Alloy 退而用了 SAT4J，即它那个用 Java 写的求解器。原生求解器链接的，是 four-loops 所固定的 nixpkgs 里的 glibc 和 `libstdc++`：若用别的 JDK，如 NixOS 上的 Temurin，请把那个 `libstdc++` 所在的文件夹交给 `LD_LIBRARY_PATH`（[环境](../reference/environment.md)）。[设置](../reference/settings.md)里的 `solver = "sat4j"`，则是点名要 SAT4J：请把它删掉。

</details>

<details><summary>构建到别的文件夹，或在 four-loops 之外使用</summary>

`make natives` 构建到您的缓存里与其源代码相应的文件夹；凡源代码相同的 four-loops 克隆和工作树，都共用这个文件夹，`scripts/build-native-solvers.sh --where` 会说出它在哪里。脚本一经改动，便构建到另一个专属的文件夹。

若要构建到任何别处，比如 CI 运行器上，请写明文件夹：`scripts/build-native-solvers.sh <folder>`，再自行把 `FOUR_LOOPS_ALLOY_NATIVE` 设为它。

在 four-loops 之外运行的 Alloy，如 `alloy6 exec`，只要其 JVM 得到 `-Dalloy.native.lib.minisat=<folder>/libminisat.so`，就会加载它；所指的文件若不存在，则退回 jar 自带的那份，并不报错。

</details>

## 选定 scope 和 confirm_scope

两者都设在项目的 [`four-loops.toml`](../reference/settings.md) 的 `[claims]` 表里：

```toml
[claims]
scope = 3
confirm_scope = 5
```

- **每项推导的检验<sup>[📚](../lexicon.md#检验 "check")</sup>，主要开销都在 `scope`**：它是每个签名的原子数。请保留默认值 3，除非某个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的论断需要更多原子，才能显出其所言。
- **`confirm_scope` 只在推导的检验将要失败时才花时间**：以 `scope` 运行而失败的检验，会以 `confirm_scope` 再运行一次，仍然失败才算失败。把它调低，最低到 `scope`，可以省下这段时间；风险是，有的失败本来会由更大的范围<sup>[📚](../lexicon.md#范围 "scope")</sup>驳倒。

设置一改，缓存便不命中：下一次检查会运行 Alloy。

## 为繁重的论断延长时限

每条命令原有 60 秒，可以多给一些：

```toml
[claims]
timeout = 180
```

超过 `timeout` 的命令便是未决：`check` 以状态 3 退出，除非它另外发现了错误；对该文件的判定也不保存。论断自带的 `check` 命令，必须穷尽其范围才能通过，在缓慢或繁忙的机器上，如共用的 CI 运行器，最容易超时。

## 缩小论断自身的范围

给每条命令以最小的范围，只要仍足以检验它所写明的；只给有需要的签名以更大的范围。设置里的 `scope` 不适用于论断自带的命令：每条都在它自己写明的范围内运行，如 `check Placed for 4`。

```alloy
check Placed for 3 but 5 Book
```

范围越小，试过的案例越少，所以在范围 3 内成立的论断，说得比在范围 4 内成立的少。

## 另请参阅

- [概念的论断](../reference/claims.md)：每项检验问的是什么。
- [Alloy 为什么慢，或快](../why/why-alloy-is-slow-or-fast.md)：Alloy 6.2 为什么一拿到手就慢，four-loops 又为此做了什么。

<!-- translates fad214149133034c013cded9f172c67350253614 -->
