# 發布版本

本指南寫給維護 four-loops 的人。它在 GitHub 和 crates.io 上發布一個版本，[安裝指南](install-four-loops.md)讓大家都從那裡取得程式。您提升版本號，並推送 `main`。`.github/workflows/ci-cd.yml` 中有一個工作流程，**CI/CD**，由它在 GitHub 上建立發行版，且僅在儲存庫公開時如此。然後，由您發布 crate。

## 提升版本號

1. 把新的版本號，例如 `0.3.0`，寫入 `Cargo.toml`，以及安裝指南的 *See that it works*（看看它是否可用）一節。有一個測試會比較這兩處。

2. 讓 cargo 把它寫入 `Cargo.lock`，然後執行各項檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>：

   ```console
   $ nix develop
   $ cargo update --workspace
   $ make check
   ```

3. 補齊譯文。`make book` 會指名自翻譯以來有了改動的每個頁面，並附上顯示該改動的命令；補齊之前，書會把此事告訴讀者。

4. 全部提交，並推送 `main`。

執行結束之後，[發行頁面](https://github.com/piotr-yuxuan/four-loops/releases)會顯示新版本，並有一個同名的標籤，位於您所推送的提交上。其說明附有連結，指向自前一個發行版以來的改動。

一個版本只發布一次。只要 `main` 上的版本已有標籤，推送便不發布任何東西。版本若尚無標籤，例如因為某項檢查失敗，則由下一次通過的推送來發布，不論那次推送改動了什麼。

## 發布 crate

等發行版已在 GitHub 上之後再做，因為 `cargo binstall` 從那裡取得程式。

1. 把公開儲存庫乾淨地複製（clone）一份，停在這個發行版上，因為 crate 會儲存它所由來的提交的雜湊值。shell 會帶來 Rust，建置還需要您機器上的 C 編譯器：

   ```console
   $ git clone --branch 0.3.0 https://github.com/piotr-yuxuan/four-loops four-loops-0.3.0
   $ cd four-loops-0.3.0
   $ nix develop
   ```

2. 第一次須登入，所用的權杖（token）取自[您在 crates.io 的帳戶](https://crates.io/settings/tokens)：

   ```console
   $ cargo login
   ```

3. 讀一遍 crate 所含內容的清單。其中有原始檔以及它們所嵌入的內容，如 `Cargo.toml` 裡的 `include` 所述，而沒有 `docs/` 的任何頁面：

   ```console
   $ cargo package --list
   ```

4. 發布它。cargo 會先單憑 crate 建置程式：

   ```console
   $ cargo publish --locked
   ```

**crates.io 上的版本永遠留在那裡**。`cargo yank --version 0.3.0 four-loops` 使新專案不會取用有錯的版本，但不刪除任何東西。

## 發布第一個版本

私有儲存庫轉為公開時，GitHub 不啟動任何執行。因此，第一個發行版要等到下一次對 `main` 的推送，或等到您手動啟動的一次執行：

1. 趁儲存庫仍為私有，推送 `main`，並等到執行在 Linux 和 macOS 上都變綠。它不發布任何東西。
2. 把儲存庫設為公開。
3. 啟用 GitHub Pages，一次即可：打開 **Settings**、**Pages**，選擇 **GitHub Actions** 作為來源。從下一次執行起，對 `main` 的每次推送，只要通過，都會把文件作為一本書放到 <https://piotr-yuxuan.github.io/four-loops/>。
4. 依次打開 **Actions**、**CI/CD**、**Run workflow**，選 `main`。或者，在終端機裡：

   ```console
   $ gh workflow run ci-cd.yml --ref main
   ```

5. 等發行版已在那裡，便[發布 crate](#發布-crate)。
6. 照安裝指南做一遍，用 cargo 和不用 cargo 都做，在一台 Linux 機器上，也在一台 macOS 機器上。

## 瞭解推送會啟動什麼

| 作業 | 做什麼 | 何時 |
|---|---|---|
| `check` | 在 `nix develop` 中執行 `make check`，在 Linux 上和 macOS 上 | 每次推送到任何分支時，以及遇到來自 fork 的 pull request 時 |
| `build` | Linux 和 macOS 的程式，以及 crate，cargo 再由 crate 建置一次程式；然後每個程式都照安裝指南做一遍，並檢驗一個新專案的論斷 | 同上 |
| `book` | 用 `make book` 把文件做成一本四種語言的書；連結若斷，或書中未列出某個頁面，它便拒絕 | 同上 |
| `release` | 版本沒有標籤時，建立發行版，附上兩個封存檔 | 在公開儲存庫的 `main` 上，`check` 和 `build` 通過之後 |
| `pages` | GitHub Pages 上的書 | 在公開儲存庫的 `main` 上，`check` 和 `book` 通過之後 |

- **儲存庫為私有時，其執行是要付費的**。GitHub 從您的帳戶所包含的用量中扣除。2026 年 12 月，[一分鐘的費用](https://docs.github.com/en/billing/reference/actions-runner-pricing)在 Linux 上為 0.006 美元，在 macOS 上為 0.062 美元。公開儲存庫的執行免費。
- **fork 不發布任何東西**，pull request 也不發布。
- **對 `main` 的第二次推送，會等第一次的執行結束**，因此沒有哪次發布會中途截斷。

## 執行失敗時

| 您看到什麼 | 該做什麼 |
|---|---|
| `check` 或 `build` 失敗 | 修復它，再次推送：什麼也沒有發布，這個版本號仍可使用。 |
| `check` 在 `tests/claims.rs` 的某個測試上失敗，而此前是通過的 | 重新執行失敗的作業：這些測試中有幾個只給 Alloy 一秒，GitHub 的機器若繁忙，便可能超出。 |
| `release` 或 `pages` 因 GitHub 沒有回應而失敗 | 在該次執行的頁面上，重新執行失敗的作業。 |
| `book` 失敗 | 修復它所指名的連結或清單，再次推送。發布不等它，原來的書也留在原處。 |
| `pages` 失敗，而 Pages 沒有啟用 | 啟用它，然後啟動一次新的執行，兩者都[如第一個版本那樣](#發布第一個版本)。 |
| `release` 說該版本已有標籤 | 提升版本號。標籤即使在其發行版刪除之後，仍佔著它的版本號。 |
| 所發布的程式有錯 | 修復它，並發布一個更高的版本。讓有錯的那個留在那裡，標為預發行版（pre-release），使 `latest` 通向別處，並 yank 它的 crate。 |

<!-- translates dd56fbeec9642754414b792534bf11b689dd4e74 -->
