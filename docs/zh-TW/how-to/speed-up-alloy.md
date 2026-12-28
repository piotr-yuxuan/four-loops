# 讓 Alloy 更快

照這份指南做完，凡 `four-loops check` 要請 Alloy 來試您的論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>之處，耗時都會縮短。改動論斷之後檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>變慢，或者它說 `undecided: a command passed its deadline`（未決：某道命令超過時限），您就用得著它。論斷沒有改動，檢查讀的是快取，以下種種便一概用不著。

您需要一個能執行 `four-loops check` 的專案，並已備好 [Alloy 和 JDK](install-four-loops.md#要提出論斷就給它-alloy)。建置求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>，則需要一份複製（clone）下來的 four-loops 儲存庫、Linux、nix 和網路。

## 測量現狀

繞過快取，重新執行 Alloy：

```console
$ four-loops check --fresh
...
claims: ... checks passed in ... ms, minisat with the jar's natives, ...
...
```

加上 `--fresh`，`claims:` 一行除了 Alloy 所用的毫秒數，還給出執行的是哪個求解器。先從求解器入手，再看您自己的論斷裡慢在哪裡：

```mermaid
flowchart TD
  S{"執行的是哪個求解器？"}
  S -->|"minisat with the jar's natives"| B["建置最佳化過的"]
  S -->|"sat4j"| L["原生的沒有載入：幫它找到所需的函式庫"]
  S -->|"minisat with optimised natives"| W{"時間花在哪裡？"}
  W -->|"論斷自己的命令"| O["縮小它自己的範圍"]
  W -->|"推導的檢驗，試了兩遍"| C["調低 confirm_scope"]
  W -->|"超過時限的命令"| T["延長時限"]
```

[Alloy 為什麼慢，或快](../why/why-alloy-is-slow-or-fast.md)列出了一個專案的論斷在各個求解器上的耗時。

## 建置最佳化過的原生求解器

jar 裡的 MiniSat，編譯時沒有最佳化。這樣建置出來的仍是同一個，只是經過了最佳化。

1. 在這份複製下來的 four-loops 儲存庫裡，建置一次：

   ```console
   $ make natives
   ...
   built: /home/me/.cache/four-loops/natives/ab4da58694ef9306
   ```

   再執行一次，會印出 `up to date`，什麼也不建置。

2. 在同一份儲存庫裡，把它連結到已安裝的 `four-loops` 旁邊；此後不論在您機器的哪個資料夾裡，後者都能找到它，一個變數也不必設：

   ```console
   $ make install
   ...
   linked: /home/me/.local/share/four-loops
   checked without a development shell: claims: 14 of 14 checks passed in 427 ms, minisat with optimised natives, ...
   ```

   在這份儲存庫本身裡，請重新進入 `nix develop`：它把 `FOUR_LOOPS_ALLOY_NATIVE` 設為求解器所在的資料夾；與其原始碼相應的求解器若缺失，它會用一行說明。

3. 確認它已載入：再執行一次 `four-loops check --fresh`。`claims:` 一行寫著 `minisat with optimised natives`，耗時也降了下來。

求解器是快取的鍵的一部分，所以換了求解器之後，第一次檢查會執行 Alloy。

<details><summary>那一行仍寫著 <code>sat4j</code></summary>

原生求解器沒有載入，Alloy 退而用了 SAT4J，即它那個用 Java 寫的求解器。原生求解器連結的，是 four-loops 所固定的 nixpkgs 裡的 glibc 和 `libstdc++`：若用別的 JDK，如 NixOS 上的 Temurin，請把那個 `libstdc++` 所在的資料夾交給 `LD_LIBRARY_PATH`（[環境](../reference/environment.md)）。[設定](../reference/settings.md)裡的 `solver = "sat4j"`，則是點名要 SAT4J：請把它刪掉。

</details>

<details><summary>建置到別的資料夾，或在 four-loops 之外使用</summary>

`make natives` 建置到您的快取裡與其原始碼相應的資料夾；凡原始碼相同的，不論是另一份複製下來的 four-loops 儲存庫，還是它的工作樹，都共用這個資料夾，`scripts/build-native-solvers.sh --where` 會說出它在哪裡。腳本一經改動，便建置到另一個專屬的資料夾。

若要建置到任何別處，比如 CI 執行器上，請寫明資料夾：`scripts/build-native-solvers.sh <folder>`，再自行把 `FOUR_LOOPS_ALLOY_NATIVE` 設為它。

在 four-loops 之外執行的 Alloy，如 `alloy6 exec`，只要其 JVM 得到 `-Dalloy.native.lib.minisat=<folder>/libminisat.so`，就會載入它；所指的檔案若不存在，則退回 jar 裡附帶的那份，並不報錯。

</details>

## 選定 scope 和 confirm_scope

兩者都設在專案的 [`four-loops.toml`](../reference/settings.md) 的 `[claims]` 表裡：

```toml
[claims]
scope = 3
confirm_scope = 5
```

- **每項推導的檢驗<sup>[📚](../lexicon.md#檢驗 "check")</sup>，主要開銷都在 `scope`**：它是每個簽章的原子數。請保留預設值 3，除非某個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的論斷需要更多原子，才能顯出其所言。
- **`confirm_scope` 只在推導的檢驗將要失敗時才花時間**：以 `scope` 執行而失敗的檢驗，會以 `confirm_scope` 再執行一次，仍然失敗才算失敗。把它調低，最低到 `scope`，可以省下這段時間；風險是，有的失敗本來會由更大的範圍<sup>[📚](../lexicon.md#範圍 "scope")</sup>駁倒。

設定一改，快取便未命中：下一次檢查會執行 Alloy。

## 為繁重的論斷延長時限

每道命令原有 60 秒，可以多給一些：

```toml
[claims]
timeout = 180
```

超過 `timeout` 的命令便是未決：`check` 以狀態 3 結束，除非它另外發現了錯誤；對該檔案的判定也不儲存。論斷自己的 `check` 命令，必須窮盡其範圍才能通過，在緩慢或繁忙的機器上，如共用的 CI 執行器，最容易逾時。

## 縮小論斷自身的範圍

給每道命令以最小的範圍，只要仍足以檢驗它所寫明的；只給有需要的簽章以更大的範圍。設定裡的 `scope` 不適用於論斷自己的命令：每條都在它自己寫明的範圍內執行，如 `check Placed for 4`。

```alloy
check Placed for 3 but 5 Book
```

範圍越小，試過的案例越少，所以在範圍 3 內成立的論斷，說得比在範圍 4 內成立的少。

## 另請參閱

- [概念的論斷](../reference/claims.md)：每項檢驗問的是什麼。
- [Alloy 為什麼慢，或快](../why/why-alloy-is-slow-or-fast.md)：Alloy 6.2 為什麼一拿到手就慢，four-loops 又為此做了什麼。

<!-- translates fad214149133034c013cded9f172c67350253614 -->
