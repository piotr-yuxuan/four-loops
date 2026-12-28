# 改變概念的含義

照此做完，一份您曾認可<sup>[📚](../lexicon.md#認可 "accept")</sup>的[詞條](../reference/entry.md)便改了說法，有您點頭為憑，存在 git 裡。專案的某個想法變了，便用得著本篇。若那個想法還沒有詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>，請看[新增概念](add-a-concept.md)；若是代理人來問您，兩種含義要哪一種，請[回答提問](answer-a-question.md)。

新的文字由代理人提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，由您在終端機認可或婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>：

```mermaid
sequenceDiagram
  actor You as 您
  participant Agent as 代理人
  participant T as 您的終端機
  You->>Agent: 用自己的話說，應當怎樣
  Agent->>You: 一份提議在詞條旁邊等候
  Note over You,Agent: 您認可之前，詞條照舊算數
  You->>T: four-loops accept
  T->>You: 將會改動的各行
  alt 您鍵入 yes
    T->>You: 提議成為詞條，並給出一行提交命令
  else 您鍵入 no
    T->>You: 提議刪去，詞條照舊
  end
```

您也可以[自己編輯詞條](#或者自己編輯詞條)，不用代理人。

範例是小程式 `groceries` 裡的概念<sup>[📚](../lexicon.md#概念 "concept")</sup> *Basket*（購物籃）：它裝著您正打算買的東西。星期三，店裡沒有香菜；下一次下單時，您的購物籃便一聲不響地把它弄丟了。

## 請代理人提議改動

用自己的話告訴代理人，應當怎樣：

> 店裡缺貨的商品，我仍然想要。把它留在購物籃裡，讓下一張訂單帶上它。

它把改後的整份文字寫在詞條旁邊，即 `src/groceries/basket/CONCEPT.proposed.md`。若概念有[論斷](../reference/claims.md)，而改動又觸及它們，它便連 `CONCEPT.proposed.als` 一併寫好。詞條本身，它無權編輯：憑 `four-loops init` 給專案的設定和[掛鉤](../reference/hook.md)，Claude Code 會拒絕。然後它執行檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>：

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.md
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

檢查通過：提議眼下還不算數，其他代理人一律照原來的詞條行事。

## 閱讀將會改動什麼

在您自己的終端機裡，執行最後一行給出的命令。它顯示改動的各行，各在所屬的一節之下：

```console
$ cd '/home/me/groceries' && four-loops accept

Basket, in src/groceries/basket/ (1 of 1)

It has no claims.
It stands as you last accepted it.
A proposal waits, CONCEPT.proposed.md: these are the lines that it changes.

---- CONCEPT.md
  ## Operational principle
- pay for. An item that the shop has run out of is taken out, and named.
+ pay for. An item that the shop has run out of is not paid for. It stays in the basket, marked so, and the next order
+ takes it.

`yes` accepts it, `no` declines the proposal, each with words after it if you like. Anything else changes nothing.
>
```

這是您的本意嗎？改動的又只有這些嗎？要問的就是這兩句。概念若有論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>，命令還會說明它們是否成立。

## 認可，或者婉拒

**要認可**，鍵入 `yes`，願意的話附上理由。您的話會隨這次認可一同保留：

```console
> yes, I do want the coriander
Accepted: Basket.
```

提議取代詞條；若概念的那一行變了，`AGENTS.md` 裡的詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>也會重寫。

**要婉拒**，鍵入 `no`。請說明緣由，也告訴代理人：您的理由只保留在[紀事](find-out-whether-it-helps.md)裡，而它不讀紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup>。

```console
> no, say it without speaking of the shop
Declined: the proposal of Basket is removed, and it stands as you last accepted it. Your reason: say it without speaking of the shop
```

若不必再讀一遍，`four-loops decline basket` 效果相同。

**若還拿不定主意**，按 Enter。什麼都不會變，提議繼續等候。

## 提交

複製命令末尾給出的那一行，並執行它。在提交之前，別的工作樹裡都沒有您的認可。這一行只提交命令所寫的內容，連同詞彙頁提到的新概念；您另外暫存的東西，它一概不碰：

```console
This line keeps it in git, without which no other worktree has it:

git -C '/home/me/groceries' add -- '.four-loops/accepted/basket.toml' 'src/groceries/basket/CONCEPT.md' && git -C '/home/me/groceries' commit -m 'Accept Basket' -- '.four-loops/accepted/basket.toml' 'src/groceries/basket/CONCEPT.md'
```

然後請代理人把程式碼改得合乎新的含義：那裡還什麼都沒有變。

## 或者自己編輯詞條

直接寫 `CONCEPT.md` 就是，它本來就是您的。假設您在程式碼裡看膩了 `CheckoutManager`，便給 *Order*（訂單）要避開的詞添上一行：

```markdown
- checkout: say order
```

檢查看得出，這段文字已不是您認可的那一段。它無從知道是誰改的，於是來問：

```console
$ four-loops check
awaiting the owner: acceptance: Order changed since 2026-12-22: src/groceries/order/CONCEPT.md
note: page: AGENTS.md is out of step with an entry that awaits the owner, whose `accept` writes it again. For a new concept, run `four-loops page` now and commit what it writes, so that other agents find it
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

這時 `four-loops accept order` 會顯示全文，因為舊文字只留下了指紋<sup>[📚](../lexicon.md#指紋 "digest")</sup>；改了什麼，`git diff` 會告訴您。鍵入 `yes`，再用它印出的那一行提交。若不是您改的，按 Enter，然後用 git 把舊文字放回去。

## 另見

- [認可](../reference/acceptance.md)：每一種情形，以及記錄些什麼。
- [為什麼只有您能認可含義](../why/why-only-you-accept.md)。

<!-- translates 945ccfc3af33748fcb5ee1fb1c134ad638232bbb -->
