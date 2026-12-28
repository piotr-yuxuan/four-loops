# 在 CI 中和每次提交之前執行檢查

照此做完，`four-loops check` 便成了專案自身檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>的一部分：在您的機器上，每次提交之前都執行；在持續整合（CI）裡也執行，只是那裡未必裝有 four-loops。專案有了詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>，一旦有代理人或別人來提交程式碼，便用得著本篇，好讓穿牆<sup>[📚](../lexicon.md#牆 "wall")</sup>的匯入，或與詞條脫節的詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>，到此為止。

CI 能評斷什麼，要看那裡裝了什麼：

```mermaid
flowchart TD
  F{"CI 裡裝了 four-loops 嗎？"} -->|"是"| J{"也裝了 Java 和 Alloy 嗎？"}
  J -->|"是"| A["評斷詞條、牆和論斷"]
  J -->|"否"| U["評斷詞條和牆。若有論斷而別無錯誤，便是未決：狀態 3"]
  F -->|"否"| L{"哪種語言？"}
  L -->|"Python"| I["由 import-linter 評斷牆"]
  L -->|"Rust 或 Clojure"| N["CI 什麼也不評斷，由您的機器來"]
```

## 加入專案自身的檢查

專案總有一道命令，用來檢查一切，請在其中添上一行。若是新專案，`four-loops init` 給的 `Makefile` 裡已經寫好；若已有程式碼，它便把這一行印出來。以 `make` 為例：

```make
check:
	@if command -v four-loops >/dev/null; then four-loops check; else echo "four-loops is not installed: entries and walls not checked"; fi
```

從此在您的機器上，`make check` 末尾便有各個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的判定：

```console
$ make check
claims: 11 of 11 checks passed in ...
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

有的機器沒有 four-loops，例如 CI 的，或只寄來一份修補檔（patch）的人所用的；在那裡，它會照實說明，然後通過：

```console
$ make check
four-loops is not installed: entries and walls not checked
```

<details><summary>您的專案要求每個檔案都有一行授權聲明</summary>

在 `four-loops.toml` 最上方，寫成註解：`# SPDX-License-Identifier: MIT`。要求有這一行的那項檢查，請把 `.four-loops/` 排除在外：那裡只由 four-loops 寫入，加上這一行也留不住。

</details>

## 哪些情形算建置失敗

讓腳本讀結束狀態，不要讀文字：

| 狀態 | 含義 | 建置 |
|---|---|---|
| 0 | 通過，即便有什麼在等候負責人 | 繼續 |
| 1 | 有錯誤須修復 | 失敗 |
| 2 | 檢查無法執行：這個資料夾及其上層沒有 `four-loops.toml`，或者設定無法解讀 | 失敗 |
| 3 | 未決：有論斷，卻沒有 Alloy 來檢驗，或者時間不夠 | 由您選定 |

- **詞條還在等候點頭，建置絕不會因此失敗**。負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>儘管睡，代理人照樣可以把工作做完。
- **若只想放過未決的論斷**<sup>[📚](../lexicon.md#論斷 "claim")</sup>，別的一概不放過，而 CI 裝了 four-loops，卻沒有 Java 和 Alloy，請寫 `four-loops check || [ $? -eq 3 ]`。

## 沒有 four-loops 時在 CI 中檢查牆

若是 Python，讓 CI 安裝 [import-linter](https://import-linter.readthedocs.io)，依 `four-loops page` 寫在 `.four-loops/walls/` 裡的檔案執行；此處的套件放在 `src/` 裡：

```console
$ pip install import-linter
$ PYTHONPATH=src lint-imports .four-loops/walls/import-linter.ini
...
Contracts: 8 kept, 0 broken.
```

- **提交之前執行 `four-loops page`，再把那個檔案與其餘的一同提交**。那個檔案若已脫節，`check` 只是附註一句，CI 卻會依照從前的牆來評斷。
- **import-linter 看到的比 `four-loops check` [略少一些](../reference/walls.md#沒有-four-loops-的伺服器上的牆)**；在您的機器上，仍以後者為準。

Rust 和 Clojure 沒有這樣的檔案：要在 CI 中檢查牆，請在那裡裝上 four-loops。

## 每次提交之前檢查

把掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>寫進 `.githooks/pre-commit`，這個檔案隨專案保存：

```sh
#!/bin/sh
# Before each commit: the concepts' entries, claims and walls, where four-loops is installed.
if command -v four-loops >/dev/null; then
    four-loops check
else
    echo "four-loops is not installed: entries and walls not checked"
fi
```

然後設為可執行，再告訴 git 到哪裡去找。每複製（clone）一份儲存庫，都須把第二行執行一次：

```console
$ chmod +x .githooks/pre-commit
$ git config core.hooksPath .githooks
```

從此 git 到那個資料夾裡去找所有掛鉤，不再看 `.git/hooks/`：您原有的掛鉤，請搬過去。穿牆的匯入，再也進不了提交：

```console
$ git commit -am "Pay from the basket"
error: wall: src/basket/mod.rs:3: `crate::order::Order` crosses the wall between basket and order. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
...
failed: 1 error
```

- **若沒有論斷改動過，便不啟動 Alloy，用不了一秒**。
- **讀的是資料夾裡現有的檔案，而不是暫存的版本**：檔案若有錯誤，即便沒有放進這次提交，也會把提交攔下。

## 另見

- [命令](../reference/commands.md#結束狀態)：結束狀態的完整說明。
- [修復穿牆的匯入](mend-an-import-that-crosses-a-wall.md)。
- [給 Alloy 提速](speed-up-alloy.md)：若論斷一改動，檢驗便慢。

<!-- translates 0ab9b692895d4db75cdb07ebc92daf10e45dce49 -->
