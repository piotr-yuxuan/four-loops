# 设置

`four-loops.toml` 标明 four-loops 项目的根，并说明概念<sup>[📚](../lexicon.md#概念 "concept")</sup>在哪里。各文件夹和词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>所在的文件，都写成从项目的根算起的路径，且都在项目之内。

```toml
concepts = "src"
syncs = "src/syncs"
shared = "src/shared"
page = "AGENTS.md"

[claims]
scope = 3
confirm_scope = 5
solver = "minisat"
timeout = 60
```

| 键 | 默认值 | 含义 |
|---|---|---|
| `concepts` | 必填 | 在哪个文件夹之下寻找概念。该文件夹必须存在。 |
| `syncs` | 无 | 同步（即概念之间的反应）所在的文件夹；同步若有 [`TIES.als`](claims.md#跨概念的论断)，也在这里。文件夹可以尚不存在。 |
| `shared` | 无 | 名字、路径和其他没有含义的值所在的文件夹。文件夹可以尚不存在。 |
| `page` | `"AGENTS.md"` | 存放[词汇页](page.md#词汇页的位置)的文件，除 `four-loops.toml` 本身以外，哪个都可以。文件可以尚不存在。 |
| `[claims] scope` | `3` | 在 four-loops 自行推导的检验里，每个签名有多少个原子。 |
| `[claims] confirm_scope` | `5` | 推导的检验若不通过，先以这个范围再试一次，然后才判为失败。 |
| `[claims] solver` | `"minisat"` | 求解器，以 Alloy 的标识符写出：`minisat` 或 `sat4j`。 |
| `[claims] timeout` | `60` | Alloy 的一条命令至多用多少秒。命令一超时，便没有判定。 |

写了表中没有的键，便是错误，错误信息会指出是哪一个。

## 只有词语，没有墙

`syncs` 和 `shared` 须一同出现：设置要么两个都写，要么都不写。两个都不写的项目，代码不在概念的文件夹里，所以有词语而没有[墙](walls.md)：

```toml
concepts = "docs/words"
```

这样一来，[词汇页](page.md#没有墙的项目的词汇页)不提代码该放在哪里；`check` 不读导入，也不读本该放在 `syncs` 文件夹里的 `TIES.als`；[钩子](hook.md)对名字不置一词。其余一切照旧。两个若只写一个，则是错误：

```text
error: four-loops.toml: it names `syncs` and not `shared`: name both, or neither where the project has words and no walls
```

## 项目在哪里

从当前文件夹起逐级向上，最近一个含有 `four-loops.toml` 的文件夹，就是项目所在。最远只找到 git 仓库的根，所以每个工作树自成一个项目。

## 哪些文件夹是概念的

`concepts` 之下的文件夹，不论多深，只要含有 `CONCEPT.md` 或 `CONCEPT.proposed.md`（见[词条](entry.md)），就是某个概念的文件夹。`concepts` 文件夹本身不是。别处的 `CONCEPT.md`，例如模板或示例里的，只是普通文件。

寻找文件时，以 git 所见的文件树为准：git 忽略的不算，项目之内的另一个仓库也不算。

<!-- translates f6271d58c03bf92f0c47cabbc230ad76385b271e -->
