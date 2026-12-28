# 回答提問

照此做完，您的回答便已記下，您也知道代理人會拿它怎麼辦。代理人發現一份詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>有兩種讀法時，用得著本篇：它不替您選，而是把一個小案例連同兩種結局<sup>[📚](../lexicon.md#結局 "ending")</sup>送到您面前。若等著您點頭的是一段文字，並沒有提問<sup>[📚](../lexicon.md#提問 "question")</sup>，請看[改變概念的含義](change-what-a-concept-means.md)。

範例出自一個小程式 `groceries`，它替您買菜。每個購物籃裡可以選一件商品作禮物，由店裡包裝。有個代理人發現，*Basket*（購物籃）的詞條沒有說，作禮物的那件商品取出之後，禮物怎麼辦。

## 看看什麼在等候

執行檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>。它點出每個待答的提問，照樣通過：

```console
$ four-loops check
awaiting the owner: question: gift-taken-out, about Basket, is open
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops question answer gift-taken-out`
```

請在閱讀帶有這個提問的提交之前作答：提問的檔案裡，代理人偏向哪個結局，寫得明明白白。

然後選擇在哪裡回答：

| 在哪裡 | 何時 | 您做什麼 |
|---|---|---|
| [在 Claude 的對話方塊裡](#在-claude-的對話方塊裡回答) | 您使用 Claude Code | 選一項 |
| [在終端機](#在終端機回答) | 您不想為此動用代理人 | 鍵入一個數字 |
| [在交談中](#在交談中回答) | 您正與代理人說著話 | 用自己的話說出來 |

## 在 Claude 的對話方塊裡回答

在專案根目錄啟動 Claude Code，鍵入：

```text
/open-questions
```

或者問 Claude 有什麼在等您。它為每個提問開啟一個對話方塊，一個接一個。框中文字一律取自提問的檔案，Claude 自己怎麼理解都不算數：

```text
Ada puts ten items in her basket, and chooses the chocolates as the gift to be wrapped. On Friday she takes the chocolates out of the basket. She goes to the checkout. You choose what becomes of a gift whose item has been taken out.

What then? If neither, type: neither, then what is.

  Not now
    Nothing changes.
  Nothing is wrapped, until she chooses another gift.
    She pays for nothing that she took out, but she has one more thing to do.
  The chocolates are still the gift, and she pays to have them wrapped.
    She has nothing to do, but she pays to wrap what she will not get.
```

**選出合您本意的結局**。假如您就是 Ada，希望在螢幕上看到什麼？`Not now` 排在最前，是因為桌面應用程式開啟對話方塊時，已選取第一項：在您選定一個結局或鍵入 `neither` 之前，什麼都不會記下。選定之後，會有一則通知說明已經記下，到這時才告訴您代理人原本會選哪個：

```text
four-loops: Your answer is kept: Nothing is wrapped, until she chooses another gift.
The recommendation was: Nothing is wrapped, until she chooses another gift.
Its reason: Somebody who takes an item out of the basket expects not to pay for it in any way.
To change your answer, say so.
```

應用程式可能把這則通知摺疊成一行，所以 Claude 會在最後一則訊息裡，就您答過的每一個重述一遍。倘若那個理由讓您改了主意，告訴 Claude，它會重新開啟對話方塊。

若您不想在兩者之中選一個：

- **兩個結局都不對**：鍵入 `neither`，後面寫明應當怎樣，例如 `neither, ask her when she takes it out`（都不對，她取出時問她）。它會連同您的話一起記下。
- **想給某個結局添幾句話，或者想問點什麼**：直接鍵入，例如 `the first, she took them out`（第一個，她已經取出來了）。對話方塊一概不記：由 Claude 來讀，若足以定奪這個提問，它便替您記下，與[在交談中](#在交談中回答)一樣。若您先前已親自答過，而非經由代理人，它便改為重新開啟對話方塊，由您來選。
- **沒看懂案例**：直說便是。Claude 會換一個更小的案例再問。
- **這個案例今天無關緊要**：選 `Not now`。提問仍待回答，什麼也不妨礙。
- **今天夠了**：關掉對話方塊。Claude 就此打住，其餘的提問等著就是。

<details><summary>對話方塊寫著 <code>four-loops did not put this question</code></summary>

它的掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>在這個工作階段裡沒有執行，您選什麼都不會記下。請在專案根目錄啟動 Claude Code，或者[把專案更新到新版](update-what-init-gave.md)，或者在終端機回答。

</details>

## 在終端機回答

在您自己的終端機裡執行檢查給出的命令。`four-loops question show` 印出等候您的每個提問，各附名字和命令：

```console
$ cd '/home/me/groceries' && four-loops question answer gift-taken-out

About Basket, from claim GiftIsItsOwn, asked on 2026-12-22.

Ada puts ten items in her basket, and chooses the chocolates as the gift to be wrapped. On Friday she takes the
chocolates out of the basket. She goes to the checkout. You choose what becomes of a gift whose item has been
taken out.

1. Nothing is wrapped, until she chooses another gift. She pays for nothing that she took out, but she has one more
thing to do.
   The entry would then say: "A basket whose gift is taken out has no gift, until another is chosen."

2. The chocolates are still the gift, and she pays to have them wrapped. She has nothing to do, but she pays to wrap
what she will not get.
   The entry would then say: "The gift in a basket stays when its item is taken out."

Answer `1`, `2` or `neither`, with words after it if you like, or `not yet`. Anything else changes nothing.
> 1, she took them out

Your answer is kept. The recommendation was 1: Somebody who takes an item out of the basket expects not to pay for it in any way.

Enter keeps your answer; another one replaces it, and `not yet` opens the question again.
>
```

此處各結局有編號，您的話寫在編號之後。每個結局下面那一句，是 *Basket* 的詞條從此會寫的話。若那個理由讓您改了主意，再鍵入另一個回答，否則按 Enter。`not yet` 讓提問繼續等著；在第一次提示時只按 Enter，什麼都不會變。

<details><summary>檢查的最後一行給出兩道命令</summary>

還有一份詞條也在等候。請按次序執行：關於那份詞條的提問先於 `four-loops accept`，因為您的回答可能改動您將要認可<sup>[📚](../lexicon.md#認可 "accept")</sup>的文字。即便您答的是 `not yet`，也照樣接著執行第二道。

</details>

## 在交談中回答

告訴代理人：「One. She took them out.」（選一。她已經把它們取出來了。）它替您記下，連同您的話，並告訴您它以為您選的是哪個結局、原先推薦的是哪個、理由何在：

```console
$ four-loops question answer gift-taken-out --choice 1 --words "She took them out."
Tell the owner this in your last message:

Your answer is kept: Nothing is wrapped, until she chooses another gift. Your words: "She took them out."
The recommendation was: Nothing is wrapped, until she chooses another gift.
Its reason: Somebody who takes an item out of the basket expects not to pay for it in any way.
To change your answer, say so.
...
```

若它會錯了意，或者那個理由讓您改了主意，說出來便是，當時說、日後說都行。它不會為此等著，而是接著問下一個提問。

<details><summary>檢查說某個提問 <code>was answered through an agent</code></summary>

若您的回答引出一句話，您認可時自會看到，別無他事。若引不出，譬如答了 `neither`，便再沒有別處會讓您看到這個以您的名義給出的回答。所以檢查請您確認：

```console
awaiting the owner: question: gift-taken-out was answered through an agent
```

`/open-questions` 會重新提出那個提問，並附上已記下的回答：選同一個結局，或鍵入 `neither`，您的話會隨之保留。或者在終端機執行 `four-loops question answer gift-taken-out`，再答一次。

</details>

## 讓回答落到實處

告訴代理人繼續，或告訴它您已作答。回答本身不改動任何詞條，接下來怎樣，取決於您選了什麼：

```mermaid
flowchart TD
  Q["您回答提問"] -->|"某個結局"| S{"這個結局給詞條添句子嗎？"}
  Q -->|"neither"| W["您自己的話說明接下來怎樣"]
  S -->|"是"| P["代理人把句子寫進詞條的提議"]
  S -->|"否"| C["代理人改動程式碼或論斷"]
  P --> A["您在原處讀到它，然後認可"]
```

命令會說明是其中哪一種；若是在對話方塊裡答的，則由 Claude 告訴您：

```console
What follows: an agent writes this sentence in the proposal of the entry, `CONCEPT.proposed.md`, and the claim that states it in `CONCEPT.proposed.als`, for the owner to accept:

  A basket whose gift is taken out has no gift, until another is chosen.

`four-loops check` keeps a note until an entry holds it.
```

[認可提議](change-what-a-concept-means.md)時，您會再讀一遍那句話。您的回答隨那次認可一同提交。

## 另見

- [提問](../reference/questions.md)：檔案、各種回答，以及如何撤回一個提問。
- [提出論斷](state-a-claim.md)：這個提問的由來。

<!-- translates 7a62ff96a0101baaa9e808be103529203e4e9596 -->
