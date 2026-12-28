# 环境

four-loops 读取下列变量。前两个由本仓库的 `nix develop` 设置；`make natives` 按仓库的源码构建好求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>之后，`FOUR_LOOPS_ALLOY_NATIVE` 也由它设置。出了这个 shell，只要 Alloy 就在[可执行文件旁边](#到哪里找-alloy)，不论是照安装指南放的，还是由 `make install` 链接的，这些变量便一个也不需要。

| 变量 | 谁需要 | 含义 |
|---|---|---|
| `FOUR_LOOPS_ALLOY_JAR` | 有[论断](claims.md)时的 `check`、`accept` 和 `question ask --claim` | Alloy 6.2 的 jar，例如 nixpkgs 的 `alloy6` 里的 `.../share/alloy/alloy6.jar`。 |
| `JAVA_HOME` | 同上三者 | JDK 17 或更高版本：four-loops 用其中的 `javac` 编译自己的运行器。 |
| `LD_LIBRARY_PATH` | 某些 JDK 上的原生求解器 | Alloy 的 JNI 求解器链接 `libstdc++`。nixpkgs 的 JDK 21 自己找得到；别的 JDK，例如 NixOS 上的 Temurin，须在此写明这个库所在的文件夹。 |
| `FOUR_LOOPS_ALLOY_NATIVE` | 想要更快的求解 | 放着 `libminisat.so` 的文件夹，这个库须经优化构建，如 `scripts/build-native-solvers.sh` 所做的那样。有了它，便不用 jar 自带的那一份：自带的编译时未经优化。在 four-loops 的仓库里，`make natives` 把它构建到用户的缓存中，放进与源码对应的文件夹 `~/.cache/four-loops/natives/<key>`，`nix develop` 再把此变量设为该文件夹（[给 Alloy 提速](../how-to/speed-up-alloy.md)）。 |
| `FOUR_LOOPS_CACHE` | 同上三者 | 存放编译好的运行器和论断判定的文件夹，供所有项目和工作树共用。未设置时，用 `XDG_CACHE_HOME` 里的 `four-loops/`；连 `XDG_CACHE_HOME` 也没有，便用 `~/.cache/` 里的。 |
| `XDG_DATA_HOME` | 同上三者 | 用户的数据文件夹，下文所说的链接就放在这里。这里没有的，到 `~/.local/share/` 去找。 |
| `CLAUDE_CODE_SESSION_ID` | 除 `hook` 之外，凡往[纪事](journal.md#一行)里添行的命令；`hook` 的会话由 Claude Code 告知，未获告知时才读取此变量 | 写在该行里的 Claude Code 会话。由 Claude Code 在自己的 shell 里设置。 |

`XDG_DATA_HOME` 和 `XDG_CACHE_HOME` 须是绝对路径，否则不算。变量为空，视同未设置。

## 到哪里找 Alloy

三样东西分别查找，次序如下：

1. 对应的变量所指的；
2. `XDG_DATA_HOME` 所指的文件夹中，照[安装指南](../how-to/install-four-loops.md)或由 `make install` 放进 `four-loops/` 的文件或链接；
3. 那里若没有这样的链接，或链接所指落空，便用 `~/.local/share/four-loops/` 里的链接。所以，即使项目自己的 shell 把 `XDG_DATA_HOME` 设为项目里的文件夹，`make install` 却把链接建在主目录里，也照样找得到 Alloy。

| 所找的东西 | 变量 | 链接 |
|---|---|---|
| Alloy 的 jar | `FOUR_LOOPS_ALLOY_JAR` | `alloy`，其中的 `share/alloy/alloy6.jar` 就是该 jar |
| JDK | `JAVA_HOME` | `jdk` |
| 优化过的求解器 | `FOUR_LOOPS_ALLOY_NATIVE` | `natives`；两者皆无时，运行 jar 自带的，速度较慢 |

求解器要用加载得了它们的 JDK，所以 `java` 从不取自 `PATH`。变量所指的东西若不存在，工具会说明，并不转而去试链接。缓存里保存的判定，属于链接所指的那个 jar 和那个求解器，所以重新 `make install` 之后，绝不会拿另一个 Alloy 的判定来作答。

没有 Alloy 可问，论断<sup>[📚](../lexicon.md#论断 "claim")</sup>便没有判定，`check` 报 `undecided`（未决；见[退出状态](commands.md#退出状态)）；`FOUR_LOOPS_ALLOY_NATIVE` 所指的文件夹不存在，jar 不是 Alloy 6.2 的，或 JDK 低于 17，也都算没有 Alloy 可问。概念<sup>[📚](../lexicon.md#概念 "concept")</sup>再多，原因也只说一次，写出该变量和查找过的每个文件夹；若是运行器无法编译，则把 JDK 和 jar 一并写出，附上 `javac` 的第一个错误：

```text
FOUR_LOOPS_ALLOY_JAR does not name the Alloy 6.2 jar, and `make install` of four-loops has linked none in /home/me/groceries/.data/four-loops or in /home/me/.local/share/four-loops
/opt/jdk-11/bin/javac cannot compile the runner against /opt/alloy6.jar; four-loops needs a JDK 17 or later and the jar of Alloy 6.2: release version 17 not supported
```

词条<sup>[📚](../lexicon.md#词条 "entry")</sup>照样检查<sup>[📚](../lexicon.md#检查 "check")</sup>；没有论断的项目，以上一概不需要。

原生求解器若无法加载，例如缺了 `LD_LIBRARY_PATH`，便由 SAT4J 代为运行，并以一条附注说明。这时 SAT4J 的判定不保存，好让原生求解器一能加载便用上：在那之前，每次检验论断都要重新询问 Alloy。[设置](settings.md)中若写明 `solver = "sat4j"`，要的便是 SAT4J 本身，判定照常保存，也没有附注。

Alloy 的主目录和临时文件，以及 Java 崩溃时的报告，都放进文件夹 `runner-...`：每次检查都在缓存之下新建一个，结束时移除。检查若遭强行终止，文件夹便留在那里，可以删去。

<!-- translates 2006439e0cc039f3fd0b9c7c22dd1230f983606a -->
