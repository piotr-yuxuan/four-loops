# 把術語表變成詞條

照此做完，專案術語表裡的定義便寫進了您認可<sup>[📚](../lexicon.md#認可 "accept")</sup>的[詞條](../reference/entry.md)，沒有哪個想法在兩處各有定義，讀取術語表的測試也照樣通過。若已有一個檔案，例如 `docs/concepts.md`，或者 `AGENTS.md` 的某一部分，說明了專案的各個想法是什麼，便用得著本篇。與代理人的一席談，就是[找出專案的概念](find-a-projects-concepts.md)裡的那一席：請先讀它，因為本篇只說不同之處。

範例是 `groceries`，它的 `docs/concepts.md` 給 *basket*（購物籃）、*pantry*（儲藏櫃）和 *order*（訂單）下了定義。它的 `AGENTS.md` 開頭幾行，便讓每個代理人去讀那裡。

任何時候，一個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>都只有一段文字算數：

```mermaid
flowchart LR
  G["術語表算數，提議等候"] -->|"您認可"| E["詞條算數，術語表只留連結和型別清單"]
  E -->|"它的程式碼搬進它的資料夾"| F["詞條算數，哪些型別歸它，由資料夾說明"]
```

## 請代理人把定義搬過去

像平常開談那樣，鍵入 `/concept-design`。代理人不向您要詞的清單。它用術語表的原話，把每個定義搬進一份詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>的提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，只就術語表裡懸而未決、自相矛盾或缺失之處來問您。

詞條的編排與術語表不同，所以請到如今所在的地方去找每樣東西：

| 術語表裡有的 | 去了哪裡 |
|---|---|
| 一樣東西是什麼：「訂單就是某人買下的東西」 | 在它那個詞的一行，*Words to use*（要用的詞）之下：`- order: what somebody has bought` |
| 它的用途，往往根本沒有寫 | 在 *Purpose*（用途）之下；若術語表從未寫過，這個句子便出自代理人，它會照實告訴您 |
| 程式碼裡型別或函式的清單 | 留在術語表裡：詞條沒有放它的地方 |
| 一個接一個的情境 | 留在術語表裡，只有詞條要講的那一個故事除外 |

## 讀過刪減之處，再認可

執行 `four-loops accept` 之前，請把代理人的最後一則訊息與舊術語表對照著讀，因為那道命令只給您看詞條，不給您看術語表：

- **它縮短或略去的句子**。詞條比冗長的定義要短。
- **各個用途**，請讀得最仔細：它們可能是您從未見過的。

## 從術語表裡去掉定義

認可一份詞條之後，請讓代理人把它的定義從術語表裡去掉，連同要用和要避開的詞，換上一個通往詞條的連結，此處是 `src/groceries/order/CONCEPT.md`。在同一次提交裡，`AGENTS.md` 中凡是通往舊定義的行，也請它改掉：代理人的最後一則訊息已點出這些行。否則下一個代理人來問訂單是什麼，會找到兩個答案。

## 若有測試讀取術語表

假設 `docs/concepts.md` 還列出了每個概念的型別，並且有一個測試，會拒絕未列入的型別：

```python
def test_every_type_belongs_to_a_concept(self):
    listed = re.findall(r"`(\w+)`", Path("docs/concepts.md").read_text())
    for file in Path("src/groceries").rglob("*.py"):
        for name in re.findall(r"^class (\w+)", file.read_text(), re.MULTILINE):
            self.assertIn(name, listed, file)
```

請一個概念一個概念地來，每一步之後測試都會通過：

1. **在 *Order* 的詞條等候之時，什麼都別改**。算數的是術語表，測試照舊讀它。
2. **認可它之後，去掉 *Order* 的定義，留下它的型別清單**。程式碼還沒有搬，哪些型別屬於 *Order*，眼下只有那份清單說得出來，`CartTransaction` 和 `PurchaseStatus` 便在其中。
3. **當 *Order* 的程式碼[搬進自己的資料夾](bring-existing-code-under-its-concepts.md)時，把它的型別從清單裡去掉**。它們歸誰，如今由資料夾來說明。在同一次提交裡改動測試，使它以資料夾所說為準：

   ```python
   def test_every_type_belongs_to_a_concept(self):
       listed = re.findall(r"`(\w+)`", Path("docs/concepts.md").read_text())
       for file in Path("src/groceries").rglob("*.py"):
           if (file.parent / "CONCEPT.md").exists():
               continue
           for name in re.findall(r"^class (\w+)", file.read_text(), re.MULTILINE):
               self.assertIn(name, listed, file)
   ```

測試只須這樣改一次，在搬動第一個概念之時。等最後一個也搬好，術語表裡剩下的，便是它的情境，以及不屬於任何概念的東西。若您的程式碼留在[分層](in-a-project-cut-into-layers.md)裡，領域層以外的型別便一直留在清單上，術語表也就一直留著。

## 另見

- [改變概念的含義](change-what-a-concept-means.md)：您點頭之後會發生什麼，以及如何婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>。
- [概念的詞條](../reference/entry.md)：各節，以及其中寫什麼。

<!-- translates 54e43ec9f268d7fcf0db9a543d5a4f654824fb35 -->
