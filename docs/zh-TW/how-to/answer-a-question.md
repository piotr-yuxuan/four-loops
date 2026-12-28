# 回答提問

照此做完，您的回答便已記下，代理人接下來如何照辦，您也心中有數。代理人發現一份詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>有兩種讀法，並不替您選，只把一個小案例連同兩種結局<sup>[📚](../lexicon.md#結局 "ending")</sup>擺到您面前；這時便用得著本篇。若等您點頭的是一段文字，並無提問<sup>[📚](../lexicon.md#提問 "question")</sup>，請看[改變概念的含義](change-what-a-concept-means.md)。

範例出自 `groceries`，一個替您買菜的小程式。每個購物籃裡可以選一件商品作禮物，由店裡包裝。代理人發現，*Basket*（購物籃）的詞條沒有交代：作禮物的商品取出之後，禮物怎麼辦。

## 看看有哪些提問待答

執行檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>。待答的提問，它逐個點名，卻照樣通過：

```console
$ four-loops check
awaiting the owner: question: gift-taken-out, about Basket, is open
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops question answer gift-taken-out`
```

請先作答，再讀帶有這個提問的提交：代理人偏向哪個結局，提問的檔案裡寫得明明白白。

接著選定在哪裡回答：

| 在哪裡 | 什麼情形 | 怎麼答 |
|---|---|---|
| [在 Claude 的對話方塊裡](#在-claude-的對話方塊裡回答) | 您用 Claude Code | 選一項 |
| [在終端機](#在終端機回答) | 不想為此動用代理人 | 鍵入數字 |
| [在交談中](#在交談中回答) | 正與代理人交談 | 用自己的話說 |

## 在 Claude 的對話方塊裡回答

在專案根目錄啟動 Claude Code，鍵入：

```text
/open-questions
```

或者問 Claude，有什麼等著您辦。每個提問各有一個對話方塊，依次開啟。框中文字一律取自提問的檔案，Claude 自己怎麼理解都不算數：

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

**選合乎您本意的結局**。您若是 Ada，希望在螢幕上看到什麼？桌面應用程式一開啟對話方塊，便已選取第一項，所以 `Not now` 排在最前：不選定結局，也不鍵入 `neither`，就什麼都不會記下。選定之後，有通知告訴您已經記下，到這時才說出代理人原本會選哪個：

```text
four-loops: Your answer is kept: Nothing is wrapped, until she chooses another gift.
The recommendation was: Nothing is wrapped, until she chooses another gift.
Its reason: Somebody who takes an item out of the basket expects not to pay for it in any way.
To change your answer, say so.
```

應用程式可能把這則通知摺疊成一行，所以 Claude 會在最後一則訊息裡，把您答過的逐一重述。看了理由若改了主意，告訴 Claude，它會重新開啟對話方塊。

若是兩個都不想選：

- **兩個結局都不對**：鍵入 `neither`，後面寫明該怎樣，例如 `neither, ask her when she takes it out`（都不對，她取出時問她）。您的話會一併記下。
- **想給某個結局添幾句話，或者想問點什麼**：直接鍵入，例如 `the first, she took them out`（第一個，她已經取出來了）。這些話對話方塊一概不記，由 Claude 來讀：若足以定奪這個提問，它便替您記下，與[在交談中](#在交談中回答)一樣。若您先前已親自答過，並非經由代理人，它便不代記，只重新開啟對話方塊，由您來選。
- **沒看懂案例**：直說便是。Claude 會換一個更小的案例再問。
- **這個案例今天無關緊要**：選 `Not now`。提問照舊待答，什麼也不耽誤。
- **今天夠了**：關掉對話方塊。Claude 就此打住，其餘的提問等著就是。

<details><summary>對話方塊寫著 <code>four-loops did not put this question</code></summary>

four-loops 的掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>沒有在這個工作階段裡執行，選什麼都不會記下。請在專案根目錄啟動 Claude Code，或[把專案更新到新版](update-what-init-gave.md)，或到終端機回答。

</details>

## 在終端機回答

檢查給出的命令，請在您自己的終端機裡執行。`four-loops question show` 則把等您回答的提問全部印出，各附名字和命令：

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

這裡的結局各有編號，您的話寫在編號之後。每個結局下面那一句，便是選了它以後，*Basket* 的詞條要寫的話。看了理由若改了主意，鍵入另一個回答，否則按 Enter。答 `not yet`，提問便繼續等著；第一次提示時只按 Enter，什麼都不會變。

<details><summary>檢查的最後一行給出兩道命令</summary>

另有一份詞條也在等您。請依次序執行：您的回答可能改動您將要認可<sup>[📚](../lexicon.md#認可 "accept")</sup>的文字，所以關於那份詞條的提問，排在 `four-loops accept` 之前。即便答的是 `not yet`，也照樣接著執行第二道。

</details>

## 在交談中回答

告訴代理人：「One. She took them out.」（選一，她已經取出來了。）它替您記下，您的話也一併留存，再告訴您：它以為您選的是哪個結局，原先推薦的是哪個，理由何在：

```console
$ four-loops question answer gift-taken-out --choice 1 --words "She took them out."
Tell the owner this in your last message:

Your answer is kept: Nothing is wrapped, until she chooses another gift. Your words: "She took them out."
The recommendation was: Nothing is wrapped, until she chooses another gift.
Its reason: Somebody who takes an item out of the basket expects not to pay for it in any way.
To change your answer, say so.
...
```

它若會錯了意，或者您看了理由改了主意，說出來便是，當時日後都行。它不為此等候，逕自去問下一個提問。

<details><summary>檢查說某個提問 <code>was answered through an agent</code></summary>

您的回答若引出一句話，認可時自會看到，無須再做什麼。若引不出，譬如答了 `neither`，這個以您的名義給出的回答，您在別處便再也見不到。所以檢查請您確認：

```console
awaiting the owner: question: gift-taken-out was answered through an agent
```

鍵入 `/open-questions`，那個提問會重新提出，並附上已記下的回答：選同一個結局，或鍵入 `neither`，您的話便隨之保留。也可以在終端機執行 `four-loops question answer gift-taken-out`，再答一次。

</details>

## 讓回答落到實處

叫代理人繼續，或告訴它，您已經答了。單憑回答，詞條一字不動；接下來怎樣，要看您選了什麼：

```mermaid
flowchart TD
  Q["您回答提問"] -->|"某個結局"| S{"這個結局給詞條添句子嗎？"}
  Q -->|"neither"| W["接下來怎樣，照您的話辦"]
  S -->|"是"| P["代理人把句子寫進詞條的提議"]
  S -->|"否"| C["代理人改動程式碼或論斷"]
  P --> A["您連上下文讀過，再認可"]
```

究竟是哪一種，命令會說明；在對話方塊裡答的，則由 Claude 告訴您：

```console
What follows: an agent writes this sentence in the proposal of the entry, `CONCEPT.proposed.md`, and the claim that states it in `CONCEPT.proposed.als`, for the owner to accept:

  A basket whose gift is taken out has no gift, until another is chosen.

`four-loops check` keeps a note until an entry holds it.
```

[認可提議](change-what-a-concept-means.md)時，那句話您會再讀一遍。您的回答，也隨那次認可一同提交。

## 另見

- [提問](../reference/questions.md)：檔案、各種回答，以及如何撤回一個提問。
- [提出論斷](state-a-claim.md)：這個提問的由來。

<!-- translates 7a62ff96a0101baaa9e808be103529203e4e9596 -->
