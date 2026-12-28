# 設定

`four-loops.toml` 標明 four-loops 專案的根，並說明其概念<sup>[📚](../lexicon.md#概念 "concept")</sup>在哪裡。各資料夾和詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>所在的檔案，都寫成從它出發的路徑，且都在專案之內。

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

| 鍵 | 預設值 | 含義 |
|---|---|---|
| `concepts` | 必填 | 在哪個資料夾之下尋找概念。它必須存在。 |
| `syncs` | 無 | 同步（即概念之間的反應）所在的資料夾；同步若有 [`TIES.als`](claims.md#跨概念的論斷)，也在這裡。它可以尚不存在。 |
| `shared` | 無 | 名字、路徑和其他沒有含義的值所在的資料夾。它可以尚不存在。 |
| `page` | `"AGENTS.md"` | 存放[詞彙頁](page.md#詞彙頁的位置)的檔案，除 `four-loops.toml` 本身以外，哪個都可以。它可以尚不存在。 |
| `[claims] scope` | `3` | 在 four-loops 自行推導的檢驗裡，每個簽章有多少個原子。 |
| `[claims] confirm_scope` | `5` | 推導的檢驗若不通過，先以這個範圍再試一次，然後才判為失敗。 |
| `[claims] solver` | `"minisat"` | 求解器，以 Alloy 的識別名稱寫出：`minisat` 或 `sat4j`。 |
| `[claims] timeout` | `60` | Alloy 的一道命令可以用多少秒。超過之後，該命令便沒有判定。 |

表中沒有的鍵是錯誤，錯誤訊息會指出是哪個鍵。

## 只有詞語，沒有牆

`syncs` 和 `shared` 須一同出現：設定或者兩個都寫，或者都不寫。兩個都不寫的專案，有詞語而沒有[牆](walls.md)，因為它的程式碼不在概念的資料夾裡：

```toml
concepts = "docs/words"
```

於是它的[詞彙頁](page.md#沒有牆的專案的詞彙頁)不提程式碼該放在哪裡；`check` 不讀任何匯入，也不讀 `TIES.als`，後者本該在 `syncs` 資料夾裡；[掛鉤](hook.md)對名字不置一詞。其餘一切照舊。兩個之中只寫一個，是錯誤：

```text
error: four-loops.toml: it names `syncs` and not `shared`: name both, or neither where the project has words and no walls
```

## 專案在哪裡

從目前資料夾起逐層向上，最近一個含有 `four-loops.toml` 的資料夾，就是專案所在。尋找到 git 儲存庫的根為止，因此一個工作樹自成一個專案。

## 哪些資料夾是概念的

`concepts` 之下的資料夾，不論多深，只要含有 `CONCEPT.md` 或 `CONCEPT.proposed.md`（見[詞條](entry.md)），就是某個概念的資料夾。`concepts` 資料夾本身不是。別處的 `CONCEPT.md`，例如範本或範例裡的，只是普通檔案。

尋找檔案時，以 git 所見的檔案樹為準：git 忽略的不算，專案之內的另一個儲存庫也不算。

<!-- translates f6271d58c03bf92f0c47cabbc230ad76385b271e -->
