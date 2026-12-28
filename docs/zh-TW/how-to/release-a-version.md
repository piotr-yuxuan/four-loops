# 發布版本

本指南寫給維護 four-loops 的人，講怎樣在 GitHub 和 crates.io 上發布一個版本；[安裝指南](install-four-loops.md)讓大家取得程式，去的正是這兩處。four-loops 寫在一個私有儲存庫裡：您在那裡提升版本號，推送 `main`。每逢星期一，一次匯出把這個 `main` 帶到公開儲存庫，合為一次提交；版本若是新的，便附上標籤。`.github/workflows/ci-cd.yml` 裡的工作流程 **CI/CD** 隨即在 GitHub 上建立發行版。最後，crate 由您來發布。

## 提升版本號

1. 把新版本號，例如 `0.3.0`，寫入 `Cargo.toml`，也寫入安裝指南的 *See that it works*（看看裝好了沒有）一節。兩處是否一致，有測試比對。

2. 讓 cargo 把它寫入 `Cargo.lock`，然後執行各項檢查：

   ```console
   $ nix develop
   $ cargo update --workspace
   $ make check
   ```

3. 補齊譯文。譯後又有改動的頁面，`make book` 會逐一指名，並附上查看改動的命令；補齊之前，書中會向讀者說明。

4. 全部提交，並把 `main` 推送到私有儲存庫。

匯出既到，它所啟動的執行也結束之後，[發行頁面](https://github.com/piotr-yuxuan/four-loops/releases)上便有了新版本，建在同名的標籤上。發行說明裡有連結，可以查看自上一個發行版以來的改動。

一個版本只發布一次，就在帶著標籤的那次提交上，標籤從此不動。那次提交若有檢查失敗，便什麼也不發布，這個版本號也就作廢：修好毛病，再提升一次版本號。這種事應當少見，因為匯出只取在私有儲存庫裡已通過檢查的提交。

## 發布 crate

`cargo binstall` 從 GitHub 取得程式，所以要等那邊的發行版建好了再做。

1. 把公開儲存庫乾淨地複製（clone）一份，停在這個發行版上，因為 crate 會記下自己出自哪次提交，存的是雜湊值。Rust 由 shell 提供，建置還要用您機器上的 C 編譯器：

   ```console
   $ git clone --branch 0.3.0 https://github.com/piotr-yuxuan/four-loops four-loops-0.3.0
   $ cd four-loops-0.3.0
   $ nix develop
   ```

2. 第一次須登入，權杖（token）到[您的 crates.io 帳戶](https://crates.io/settings/tokens)裡取：

   ```console
   $ cargo login
   ```

3. 讀一遍清單，看 crate 裡裝了什麼。照 `Cargo.toml` 裡的 `include`，其中有原始檔和原始檔所嵌入的內容，`docs/` 的頁面則一個也沒有：

   ```console
   $ cargo package --list
   ```

4. 發布。cargo 會先單憑 crate 建置一次程式：

   ```console
   $ cargo publish --locked
   ```

**版本一上 crates.io，便永遠留在那裡**。`cargo yank --version 0.3.0 four-loops` 可免新專案取用有錯的版本，卻什麼也不刪。

## 發布第一個版本

私有儲存庫轉為公開，GitHub 並不因此啟動工作流程。所以第一個發行版，要由您手動啟動一次：

1. 趁公開儲存庫尚未公開，推送它的第一個 `main`，連同其版本的標籤，等 Linux 和 macOS 上的執行結果都變綠。這時什麼也不會發布。
2. 把儲存庫設為公開。
3. 啟用 GitHub Pages，一次即可：打開 **Settings**、**Pages**，來源選 **GitHub Actions**。從下一次執行起，每次推送 `main`，只要通過，文件便會成書，放到 <https://piotr-yuxuan.github.io/four-loops/>。
4. 依序打開 **Actions**、**CI/CD**、**Run workflow**，選 `main`。也可以在終端機裡執行：

   ```console
   $ gh workflow run ci-cd.yml --ref main
   ```

5. 等 GitHub 上有了發行版，再[發布 crate](#發布-crate)。
6. 在 Linux 機器和 macOS 機器上，各照安裝指南做一遍，用 cargo 和不用 cargo 的裝法都要試。

## 推送會啟動什麼

| 作業 | 做什麼 | 何時 |
|---|---|---|
| `check` | 在 `nix develop` 中執行 `make check`，Linux 和 macOS 各一次 | 每次推送，不論推到哪個分支；fork 送來 pull request 時亦然 |
| `build` | 建置 Linux 和 macOS 的程式，也做出 crate，cargo 再由 crate 建置一次程式；然後每個程式都照安裝指南走一遍，並檢驗一個新專案的論斷 | 同上 |
| `book` | 用 `make book` 把文件做成一本四種語言的書；連結斷了，或有頁面未列入書中，便不通過 | 同上 |
| `release` | 提交若帶著其版本的標籤，便建立發行版，附上兩個封存檔 | 在公開儲存庫的 `main` 上，`check` 和 `build` 通過之後 |
| `pages` | 把書放到 GitHub Pages 上 | 在公開儲存庫的 `main` 上，`check` 和 `book` 通過之後 |

- **私有儲存庫的執行要付費**。GitHub 從您帳戶所含的用量中扣除。2026 年 12 月，[每分鐘的費用](https://docs.github.com/en/billing/reference/actions-runner-pricing)在 Linux 上為 0.006 美元，在 macOS 上為 0.062 美元。公開儲存庫執行免費。
- **fork 不發布任何東西**，pull request 也不發布。
- **第二次推送 `main`，要等第一次的執行結束**，所以發布不會中途截斷。

## 執行失敗時

| 您看到什麼 | 該做什麼 |
|---|---|
| `check` 或 `build` 失敗 | 修好便是，什麼也沒有發布。那次提交若帶著其版本的標籤，還須提升版本號：原來的號已經作廢。 |
| `check` 敗在 `tests/claims.rs` 的某個測試上，先前卻是通過的 | 重新執行失敗的作業：其中有幾個測試只給 Alloy 一秒，GitHub 的機器一忙，便可能逾時。 |
| `release` 或 `pages` 因 GitHub 沒有回應而失敗 | 在該次執行的頁面上，重新執行失敗的作業。 |
| `book` 失敗 | 照它指名的，修好連結或清單，等下一次匯出。發布不等它，原來的書也還在。 |
| `pages` 失敗，而 Pages 沒有啟用 | 先啟用 Pages，再另行啟動一次工作流程，兩步都[照第一個版本的做法](#發布第一個版本)。 |
| `release` 說標籤不在這次提交上 | 什麼也不必做；若本想發布，便提升版本號。發行版即使刪了，標籤仍佔著那個版本號。 |
| 所發布的程式有錯 | 修好程式，發布一個更高的版本。有錯的那個留著不刪，標為預發行版（pre-release），讓 `latest` 指向別處，並 yank 它的 crate。 |

<!-- translates 5f5df9ec81ade5eaf4fd74f900a222a16665737b -->
