# 只用詞語

您的專案裡有不歸 four-loops 編排的程式碼，譬如工作中與人共用的專案。您希望那裡的代理人使用專案的詞語，此外 four-loops 的一切都不要：不規定程式碼放在哪裡，不提出論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>，不用掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>，也不用技能。本篇便做到這一步，為您一個人，或為所有人，並說明如何再把它悉數撤出。

它是使用 four-loops 的[三種方式](../../../README.zh-TW.md#選擇您的方式)中的第一種。若想先拿一個範例學起，請跟著[您的第一個詞](../tutorials/your-first-word.md)做，十分鐘即可。

```mermaid
flowchart LR
  entry["<b>您寫下</b><br/>docs/words/basket/CONCEPT.md"] -->|four-loops accept| page["<b>它寫出詞彙頁</b><br/>CLAUDE.local.md 或 AGENTS.md"]
  page --> agent["<b>代理人讀到它</b><br/>工作階段開始之時"]
  agent -->|four-loops ask cart| code["程式碼，<br/>仍在今天的地方"]
```

範例是 `groceries`，一個 Python 程式。同一樣東西，它的代理人在這個檔案裡叫 *basket*（購物籃），在下一個檔案裡叫 *cart*；兩個都有人佔了，便叫 *trolley*。

## 須備之物

- `four-loops`，在您自己的 `PATH` 裡：[安裝 four-loops](install-four-loops.md)。Java 和 Alloy 都用不著。您的同事什麼也不需要。
- 這樣做的權利。在工作中，請先問清楚，您可否在那台機器上執行自己帶來的程式，可否把專案的詞語寫進代理人會讀的檔案。

## 選定誰看得到

| | 為自己 | 為專案 |
|---|---|---|
| 詞彙頁放在 | `CLAUDE.local.md` | `AGENTS.md` |
| Git | 全部忽略 | 全部保留 |
| 須徵得誰的同意 | 無須任何人 | 您的同事 |
| 誰的代理人認得這些詞 | 您的，用 Claude Code，在這個資料夾裡 | 所有人的 |
| 須留意什麼 | 沒有歷史，別的工作樹和複製（clone）出去的儲存庫裡都沒有它們，而 `git clean -x` 會把它們刪去 | 詞條每次改動之後，須由裝有 four-loops 的人執行 `four-loops page` |

若拿不定主意，先為自己做起。日後再[交給專案](#交給專案)，不過幾分鐘的事。

## 為自己設定

在專案根目錄，告訴 git 不要理會四個地方。這道命令寫入的檔案只屬於您，別人看不到。其中各行從儲存庫的根目錄算起，而那可能在您的專案之上；空的那一行，是防您原有的最後一行沒有換行，把兩者隔開：

```bash
here="/$(git rev-parse --show-prefix | sed 's/[][*?\\]/\\&/g')"
cat >> "$(git rev-parse --git-path info/exclude)" <<END

${here}four-loops.toml
${here}CLAUDE.local.md
${here}docs/words/
${here}.four-loops/
END
```

若您親手來寫，請寫 `docs/words/`，不要寫 `docs/words/*`。four-loops 按 git 所見的目錄樹尋找詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>，用後一種寫法，它便一份也找不到。

然後寫 `four-loops.toml`：

```toml
concepts = "docs/words"
page = "CLAUDE.local.md"
```

其中既沒有 `syncs`，也沒有 `shared`，所以專案[有詞語而沒有牆](../reference/settings.md#只有詞語沒有牆)。

最後寫 `docs/words/README.md`，詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>會讓代理人去讀它：

```markdown
# The words of groceries

Each folder here holds the entry of one word. Ada answers for them: ask her before you change one.
```

### 團隊已有 `AGENTS.md` 時

唯有在啟動所在的資料夾及其上層，都沒有 `CLAUDE.md`、`.claude/CLAUDE.md` 或 `CLAUDE.local.md` 時，Claude Code 才會自行讀取 `AGENTS.md`（見[它的文件](https://code.claude.com/docs/en/memory.md)，2026 年 12 月 27 日查閱）。所以，若您的團隊有 `AGENTS.md` 而沒有 `CLAUDE.md`，您的 `CLAUDE.local.md` 便會使它噤聲，除非您自己的設定讓 Claude Code 兩者都載入。請在您的檔案裡添一行，把它請回來；檔案裡已有的內容，這樣做都會保留：

```bash
printf '\n@AGENTS.md\n' >> CLAUDE.local.md
```

four-loops 把詞彙頁寫在那一行下面，並保留那一行。若您的團隊日後才寫 `AGENTS.md`，屆時再添這一行。

照本篇其餘各節做完之後，`git status` 不會顯示任何新東西。下次提交之前，請看上一眼。

## 寫下第一個詞

挑一個您的代理人總是弄錯的詞，只挑一個。把這段文字複製到 `docs/words/basket/CONCEPT.md`，改成這個詞在您專案裡的意思。除了關於用詞的那兩節，每一節都是[必需的](../reference/entry.md#名字和各節)：

```markdown
# Basket

## Purpose

Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle

After somebody puts items in the basket, it shows them all until it is emptied, and what it shows is what they
pay for.

## State

- For each item in the basket: how many of it.

## Actions

- put (item): one more of this item is in the basket.
- take out (item): one fewer is.
- empty: nothing is left in it.

## Words to use

- basket

## Words to avoid

- cart: say basket
- trolley: say basket
- bag: say basket

## What it is not

A record of what was bought.

## Done here and nowhere else

Deciding what somebody is about to pay for.
```

也可以由代理人替您寫，寫成同一資料夾裡的 `CONCEPT.proposed.md`。不論哪一種，都請讀過之後認可<sup>[📚](../lexicon.md#認可 "accept")</sup>它，詞彙頁也會隨之寫好：

```console
$ four-loops accept
...
> yes
Accepted: Basket.

Git ignores .four-loops/accepted/basket.toml, CLAUDE.local.md, docs/words/basket/CONCEPT.md: no other worktree and no clone will have it.
```

## 看看代理人得到什麼

請啟動一個新工作階段，因為代理人在工作階段開始時讀詞彙頁。`CLAUDE.local.md` 裡如今有了[詞彙頁](../reference/page.md#沒有牆的專案的詞彙頁)，最後一行便是您的那個詞：

```markdown
- **Basket** (`docs/words/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket). Done by it alone: deciding what somebody is about to pay for.
```

程式碼裡哪些地方用了另一個詞，代理人可以問，您也可以問：

```console
$ four-loops ask cart
*Basket* (docs/words/basket/) avoids *cart*, says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else
names that hold it (methods and constants are not read):
src/groceries/__init__.py:2: Cart (class)
src/groceries/__init__.py:6: CartManager (class)
src/groceries/api.py:1: CartItemDTO (class)
```

親手改過詞條之後，請執行 `four-loops check`：它會說這份詞條在等候您，而 `accept` 會重寫詞彙頁。

## 須知這裡沒有什麼

- **沒有什麼能阻止代理人改動詞條**，有的只是詞彙頁上的一句話，說明由誰為詞條負責。詞條在您認可之後若有改動，檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>會在事後告訴您。拒絕這種編輯的掛鉤，隨 `four-loops init` 而來，而且在這裡，它只會看守 `docs/words/`。
- **代理人添了什麼名字，沒有誰會跟它說起**。即便有掛鉤，沒有牆<sup>[📚](../lexicon.md#牆 "wall")</sup>的專案，也得不到關於名字的任何說明。
- **沒有什麼會告訴您它是否有用**。過兩個星期，請在代理人所寫的東西裡，找一找那個要避開的詞。若它出現得與從前一樣多，就把詞語撤掉。

## 交給專案

等同事都同意了，詞條也寫明了由誰負責：

1. 把詞彙頁從 `CLAUDE.local.md` 裡取出，從一個標記<sup>[📚](../lexicon.md#標記 "marker")</sup>到另一個標記。若把它遺落在那裡，檢查是不會告訴您的。若檔案裡沒有您的其他內容，請把檔案刪去。
2. 從 git 的 `info/exclude` 裡去掉那四行；若您保留 `CLAUDE.local.md`，它的那一行便留著。從 `four-loops.toml` 裡去掉 `page` 那一行。
3. 執行 `four-loops page`，它會把詞彙頁寫進 `AGENTS.md`。
4. 若專案有 `CLAUDE.md`，請在其中添上 `@AGENTS.md` 一行，除非已經有了。
5. 提交 `four-loops.toml`、`AGENTS.md`、`docs/words/` 和 `.four-loops/`。

## 悉數撤出

```bash
rm -r four-loops.toml docs/words .four-loops
rm -rf "$(git rev-parse --git-common-dir)/four-loops"
```

第二行刪去[紀事](../reference/journal.md)。紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup>放在 git 自己的資料夾裡，供整個儲存庫使用：若儲存庫裡還有別的專案或別的工作樹在用 four-loops，請略去這一行。然後從 `CLAUDE.local.md` 或 `AGENTS.md` 裡取出詞彙頁，從一個標記到另一個標記；`@AGENTS.md` 那一行若是您添的，也一併取出；再從 `info/exclude` 裡去掉您的四行。除此之外，什麼都不曾寫入。

## 進而立牆

若有一天，專案可以由您依概念<sup>[📚](../lexicon.md#概念 "concept")</sup>編排了，請在 `four-loops.toml` 裡指明 `syncs` 和 `shared`，把每份詞條搬到它的程式碼所在的資料夾，再執行 `four-loops init`，後面寫上語言，`rust`、`python` 或 `clojure`，它會給出掛鉤和技能。其餘的，見[把既有程式碼歸到概念之下](bring-existing-code-under-its-concepts.md)。

<!-- translates 9e881bd0c05b968c4412e0bc925e5c3f46d23e77 -->
