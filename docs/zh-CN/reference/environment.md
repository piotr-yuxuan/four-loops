# 环境

four-loops 读取下列变量。本仓库的 `nix develop` 设置前两个，并在 `make natives` 按其源码构建好求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>之后，设置 `FOUR_LOOPS_ALLOY_NATIVE`。在该 shell 之外，只要 Alloy 位于[可执行文件旁边](#到哪里找-alloy)，不论是按安装指南放在那里，还是由 `make install` 链接，这些变量便一个也不需要。

| 变量 | 何者需要 | 含义 |
|---|---|---|
| `FOUR_LOOPS_ALLOY_JAR` | `check`、`accept` 和 `question ask --claim`，在有[论断](claims.md)时 | Alloy 6.2 的 jar，例如 nixpkgs 的 `alloy6` 中的 `.../share/alloy/alloy6.jar`。 |
| `JAVA_HOME` | 同上三者 | JDK 17 或更高版本：four-loops 用其中的 `javac` 编译自己的运行器。 |
| `LD_LIBRARY_PATH` | 某些 JDK 上的原生求解器 | Alloy 的 JNI 求解器链接 `libstdc++`。nixpkgs 的 JDK 21 自己找得到它；其他的，例如 NixOS 上的 Temurin，需要在此给出它的文件夹。 |
| `FOUR_LOOPS_ALLOY_NATIVE` | 更快的求解 | 一个文件夹，内有经过优化构建的 `libminisat.so`，如 `scripts/build-native-solvers.sh` 所构建的。它若存在，便取代 jar 自带的那一份，后者编译时未经优化。在 four-loops 的仓库里，`make natives` 把它构建到用户缓存中与其源码对应的文件夹 `~/.cache/four-loops/natives/<key>`，`nix develop` 则把此变量设为该文件夹（[让 Alloy 更快](../how-to/speed-up-alloy.md)）。 |
| `FOUR_LOOPS_CACHE` | 同上三者 | 存放编译好的运行器和论断判定的文件夹，所有项目和工作树共享它。未设置时，为 `XDG_CACHE_HOME` 中的 `four-loops/`，否则为 `~/.cache/` 中的。 |
| `XDG_DATA_HOME` | 同上三者 | 用户的数据文件夹，存放下文所说的链接。其中没有的，到 `~/.local/share/` 里去找。 |
| `CLAUDE_CODE_SESSION_ID` | 除 `hook` 之外，每条往[纪事](journal.md#一行)里添一行的命令；`hook` 由 Claude Code 告知会话，未获告知时才读取此变量 | 该行所指名的 Claude Code 会话。Claude Code 在其 shell 中设置它。 |

`XDG_DATA_HOME` 和 `XDG_CACHE_HOME` 只有是绝对路径时才算数。空的变量视同未设置。

## 到哪里找 Alloy

三样东西各自查找，依此次序：

1. 其变量所指名的；
2. [安装指南](../how-to/install-four-loops.md)或 `make install` 放在 `four-loops/` 里的文件或链接，它位于 `XDG_DATA_HOME` 所指名的文件夹中；
3. 若那个文件夹里没有这样的链接，或链接所指落空，则为 `~/.local/share/four-loops/` 里的链接。因此，即使项目自己的 shell 把 `XDG_DATA_HOME` 设为项目的某个文件夹，而 `make install` 把链接建在用户的主目录里，也照样找得到 Alloy。

| 何物 | 变量 | 链接 |
|---|---|---|
| Alloy 的 jar | `FOUR_LOOPS_ALLOY_JAR` | `alloy`，其中的 `share/alloy/alloy6.jar` 就是该 jar |
| JDK | `JAVA_HOME` | `jdk` |
| 优化过的求解器 | `FOUR_LOOPS_ALLOY_NATIVE` | `natives`；两者皆无时，运行 jar 自带的，速度较慢 |

`java` 从不取自 `PATH`：求解器需要能够加载它们的 JDK。变量若指名了并不存在的东西，会加以说明，且不改试其链接。缓存中保存的判定，属于链接所指的 jar 和求解器，因此重新 `make install` 之后，绝不会以另一个 Alloy 的判定作答。

没有 Alloy 可问时，论断<sup>[📚](../lexicon.md#论断 "claim")</sup>没有判定，`check` 说 `undecided`（未决；见[退出状态](commands.md#退出状态)）；`FOUR_LOOPS_ALLOY_NATIVE` 所指名的若不是现有的文件夹，也按此论处，不是 Alloy 6.2 的 jar 和低于 17 的 JDK 亦然。不论有多少概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，原因只说一次。它指名该变量和查找过的每个文件夹；若是运行器无法编译，则同时指名 JDK 和 jar，并附上 `javac` 的第一个错误：

```text
FOUR_LOOPS_ALLOY_JAR does not name the Alloy 6.2 jar, and `make install` of four-loops has linked none in /home/me/groceries/.data/four-loops or in /home/me/.local/share/four-loops
/opt/jdk-11/bin/javac cannot compile the runner against /opt/alloy6.jar; four-loops needs a JDK 17 or later and the jar of Alloy 6.2: release version 17 not supported
```

词条<sup>[📚](../lexicon.md#词条 "entry")</sup>照样检查<sup>[📚](../lexicon.md#检查 "check")</sup>；没有论断的项目，以上一概不需要。

原生求解器无法加载时，例如缺少 `LD_LIBRARY_PATH`，便由 SAT4J 代为运行，并有一条附注指出此事。它的判定不予保存，好让原生求解器一旦能够加载便投入运行：在那之前，每次检验论断都重新询问 Alloy。[设置](settings.md)中的 `solver = "sat4j"` 要的则是 SAT4J 本身，其判定予以保存，也没有附注。

Alloy 的主目录和临时文件，以及 Java 崩溃时的报告，都放进文件夹 `runner-...`，每次检查在缓存之下创建它，结束时移除。检查若遭强行终止，会把它留在那里：可以删去。

<!-- translates 2006439e0cc039f3fd0b9c7c22dd1230f983606a -->
