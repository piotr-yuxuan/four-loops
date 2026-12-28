# 給 Alloy 提速

照此做完，`four-loops check` 每逢請 Alloy 來試您的論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>，耗時都會縮短。若改動論斷之後檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>變慢，或者它說 `undecided: a command passed its deadline`（未決：某道命令超過時限），便用得著本篇。論斷若沒有改動，檢查只讀快取，以下種種一概用不著。

先要有一個能執行 `four-loops check` 的專案，並已備好 [Alloy 和 JDK](install-four-loops.md#要提出論斷須裝上-alloy)。若要建置求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>，還須有 Linux、nix、網路，以及一份複製（clone）下來的 four-loops 儲存庫。

## 測量現狀

繞過快取，重新執行 Alloy：

```console
$ four-loops check --fresh
...
claims: ... checks passed in ... ms, minisat with the jar's natives, ...
...
```

加上 `--fresh`，`claims:` 一行除了 Alloy 所用的毫秒數，還寫明執行的是哪個求解器。先看求解器，再看您自己的論斷慢在哪裡：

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

[Alloy 何以時快時慢](../why/why-alloy-is-slow-or-fast.md)列出了一個專案的論斷在各個求解器上的耗時。

## 建置最佳化過的原生求解器

jar 裡的 MiniSat，編譯時沒有最佳化。這裡要建置的還是它，只是經過了最佳化。

1. 在複製下來的 four-loops 儲存庫裡建置一次：

   ```console
   $ make natives
   ...
   built: /home/me/.cache/four-loops/natives/ab4da58694ef9306
   ```

   再執行一次，會印出 `up to date`，什麼也不建置。

2. 仍在這份儲存庫裡，把求解器連結到已安裝的 `four-loops` 旁邊；此後不論在您機器的哪個資料夾裡，`four-loops` 都能找到它，一個變數也不必設：

   ```console
   $ make install
   ...
   linked: /home/me/.local/share/four-loops
   checked without a development shell: claims: 14 of 14 checks passed in 427 ms, minisat with optimised natives, ...
   ```

   若就在這份儲存庫裡使用，請重新進入 `nix develop`：它會把 `FOUR_LOOPS_ALLOY_NATIVE` 設為求解器所在的資料夾；若缺少與這份原始碼相應的求解器，它會用一行說明。

3. 看看求解器載入了沒有：再執行一次 `four-loops check --fresh`。`claims:` 一行寫著 `minisat with optimised natives`，耗時也降了下來。

快取的鍵裡含有求解器，所以換了求解器之後，第一次檢查會執行 Alloy。

<details><summary>那一行仍寫著 <code>sat4j</code></summary>

原生求解器沒有載入，Alloy 便退用 SAT4J，那是它用 Java 寫的求解器。原生求解器連結的，是 four-loops 所固定的 nixpkgs 裡的 glibc 和 `libstdc++`：若用別的 JDK，如 NixOS 上的 Temurin，請把那個 `libstdc++` 所在的資料夾寫入 `LD_LIBRARY_PATH`（[環境](../reference/environment.md)）。[設定](../reference/settings.md)裡若有 `solver = "sat4j"`，便是點名要 SAT4J：請刪掉。

</details>

<details><summary>建置到別的資料夾，或在 four-loops 之外使用</summary>

`make natives` 把求解器建置到您的快取裡，一份原始碼對應一個資料夾；凡原始碼相同的，不論是另一份複製下來的 four-loops 儲存庫，還是它的工作樹，都共用這個資料夾，它在哪裡，`scripts/build-native-solvers.sh --where` 會說。腳本一經改動，便另建置到一個專屬的資料夾。

若要建置到別處，比如 CI 執行器上，請寫明資料夾：`scripts/build-native-solvers.sh <folder>`，再自行把 `FOUR_LOOPS_ALLOY_NATIVE` 設為這個資料夾。

在 four-loops 之外執行的 Alloy，如 `alloy6 exec`，給它的 JVM 加上 `-Dalloy.native.lib.minisat=<folder>/libminisat.so`，也會載入這個求解器；所指的檔案若不存在，則退回 jar 裡附帶的那份，並不報錯。

</details>

## 選定 scope 和 confirm_scope

兩者都寫在專案的 [`four-loops.toml`](../reference/settings.md) 裡，歸 `[claims]` 表：

```toml
[claims]
scope = 3
confirm_scope = 5
```

- **每項推導的檢驗<sup>[📚](../lexicon.md#檢驗 "check")</sup>，主要開銷都在 `scope`**：它是每個簽章的原子數。請保留預設值 3，除非某個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的論斷要有更多原子，才看得出說的是什麼。
- **`confirm_scope` 只在推導的檢驗將要失敗時才花時間**：以 `scope` 執行而失敗的檢驗，會以 `confirm_scope` 再執行一次，仍然失敗才算失敗。把它調低，最低到 `scope`，可以省下這段時間；只是有的失敗，本可由更大的範圍<sup>[📚](../lexicon.md#範圍 "scope")</sup>駁倒，這樣便可能照算失敗。

設定一改，快取便未命中：下一次檢查會執行 Alloy。

## 為繁重的論斷延長時限

每道命令原有 60 秒，可以多給一些：

```toml
[claims]
timeout = 180
```

超過 `timeout` 的命令便是未決：`check` 以狀態 3 結束，除非它另外發現了錯誤；對該檔案的判定也不儲存。論斷自己的 `check` 命令，必須窮盡範圍才能通過；機器若慢若忙，如共用的 CI 執行器，最容易逾時的便是它們。

## 縮小論斷自身的範圍

每道命令的範圍，取仍足以檢驗其所言的最小值；哪個簽章要用更大的範圍，才單給它放大。設定裡的 `scope` 管不到論斷自己的命令：每道都在自己寫明的範圍內執行，如 `check Placed for 4`。

```alloy
check Placed for 3 but 5 Book
```

範圍越小，試過的案例越少，所以論斷在範圍 3 內成立，分量不及在範圍 4 內成立。

## 另請參閱

- [概念的論斷](../reference/claims.md)：每項檢驗問的是什麼。
- [Alloy 何以時快時慢](../why/why-alloy-is-slow-or-fast.md)：Alloy 6.2 為什麼開箱便慢，four-loops 又為此做了什麼。

<!-- translates fad214149133034c013cded9f172c67350253614 -->
