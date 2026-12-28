# 只取一部分，資料夾照舊

使用 four-loops，一個檔案也不必搬，也不必照單全收。從一個詞開始，覺得缺了哪一部分再添哪一部分，夠用便停。照此做完，您便知道該先取哪一部分，檔案在*您的*目錄樹裡該放在何處，日後又如何放下某一部分。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/your-folders-dark.svg">
  <img alt="同一個專案，畫了三次。第一幅，詞語放在 docs/words 裡，程式碼沒有動。第二幅，各個想法在專案原有的某一層裡有了自己的資料夾。第三幅，每個想法各有資料夾，文字和程式碼都在其中。" src="../diagrams/your-folders-light.svg">
</picture>

## 選您所缺的那一部分

每一部分都只需要詞語，不需要別的部分；也沒有哪一部分要您搬動與它無關的程式碼。

| 您發現 | 就取 | 須付出 | 其餘一概不變 |
|---|---|---|---|
| 代理人用好幾個名字稱呼一個想法 | **詞語**：每個想法一段短文 | 第一個詞，十分鐘 | 不搬程式碼；不拘語言；不用 Java，也不用掛鉤 |
| 某個想法的規矩自相矛盾 | **論斷**，只給那一個想法 | 幾行 Alloy，由代理人來寫，各寫在所要推翻的句子旁邊；還要有 Java | 其他想法不需要論斷，也不需要牆 |
| 兩個想法互相倚賴對方的內部 | **牆**，用於 Rust、Python 或 Clojure | 兩者的程式碼，都搬到各自的文字旁邊 | 旁邊沒有文字的程式碼留在原處，也不作評斷 |
| 代理人不經您同意便改動含義，或者您想有人幫忙找出想法 | **掛鉤和技能**，用於 Claude Code | `four-loops init` | 其他代理人讀的，仍是同一份詞彙頁 |

所以，*有詞語和論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>而沒有牆*<sup>[📚](../lexicon.md#牆 "wall")</sup>，大可長久如此；*只在最要緊的兩個想法周圍立牆，其餘程式碼照舊*，也是一樣。

## 寫明想法放在哪裡

在 `four-loops.toml` 裡寫上幾行，four-loops 便合乎您的目錄樹。文字放在 `concepts` 資料夾裡；串連兩個想法的東西，放在 `syncs`；純粹的值，例如日期或路徑，放在 `shared`：專案想要牆時，才須寫明後兩個。資料夾叫什麼名字，由您來定。

### 什麼都不搬

詞語放在單獨的資料夾裡，程式碼留在原處。沒有牆：

```toml
concepts = "docs/words"
```

照[只用詞語](take-the-words-alone.md)去做，無論為自己，還是為整個團隊，幾分鐘便可設定妥當。

### 放進現有的分層裡

您的專案把想法放在一層，使用案例放在另一層。各個想法便在前一層裡有自己的資料夾：

```toml
concepts = "src/groceries/domain"
syncs = "src/groceries/use_cases"
shared = "src/groceries/domain/shared"
```

您的分層，以及您自己的分層測試，都照舊：[在分層的專案裡](in-a-project-cut-into-layers.md)。

### 每個想法一個資料夾

適用於新專案，或您樂意重新編排的專案：

```toml
concepts = "src"
syncs = "src/syncs"
shared = "src/shared"
```

## 一次一個想法

想法的文字經您認可<sup>[📚](../lexicon.md#認可 "accept")</sup>，程式碼又在文字旁邊，四周便有了牆。程式碼若不在任何想法的資料夾裡，檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>並不因此失敗，只有共用資料夾除外；所以專案可以一次一個想法，逐步歸到牆後：

```mermaid
flowchart LR
  W["一個詞，<br/>不搬程式碼"] --> S["文字已認可"]
  S --> M["程式碼搬進<br/>自己的資料夾"]
  M --> N["下一個想法，<br/>下星期，或作罷"]
  N --> W
```

還有多少在外面，檢查的 `walls:` 那一行會數出來，進展到哪裡，一看便知：

```text
walls: 40 files and 212 imports read, 31 files in no concept's folder
```

[把既有程式碼歸到概念之下](bring-existing-code-under-its-concepts.md)會帶您走完頭兩次搬動。

## 兩個專案，各走一路

- **一步一步來**：[static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage) 先有詞語。隨後程式碼分 35 次提交，搬進五個想法的資料夾，一路上，它給出的回答一個也沒有變過。
- **一舉完成**：[kb-mcp](https://github.com/piotr-yuxuan/kb-mcp) 先把[七個想法定奪下來](../why/written-again-from-seven-ideas.md)，再據此用兩天重寫了一遍。

兩者各得到了什麼，見[它帶來什麼](../why/what-it-brings.md)。

## 放下某一部分

| 要放下 | 這樣做 | 留下什麼 |
|---|---|---|
| 牆 | 從 `four-loops.toml` 裡去掉 `syncs` 和 `shared`，然後執行 `four-loops page` | 詞語、論斷、您的資料夾 |
| 某個想法的論斷 | 刪去它的 `CONCEPT.als`，然後為那個想法執行 `four-loops accept`：兩件事都須由您來做 | 想法的文字和牆 |
| 掛鉤 | 從 `.claude/settings.json` 裡去掉掛鉤的各項 | 詞彙頁，每個代理人仍會讀到 |
| 全部 | [悉數撤出](take-the-words-alone.md#悉數撤出) | 您的程式碼，原樣不動 |

## 另見

- [您的第一個詞](../tutorials/your-first-word.md)：拿一個範例，試試最小的那一部分。
- [各部分如何協作](../why/how-the-parts-work-together.md)：看看每一部分能查出什麼。

<!-- translates 56519ac2441ff7ced75a2378543bc5f4acbf55fc -->
