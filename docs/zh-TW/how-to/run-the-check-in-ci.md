# 在 CI 中和每次提交之前執行檢查

照此做完，`four-loops check` 便成了專案自身檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>的一部分：在您的機器上，每次提交之前執行；在持續整合（CI）裡也執行，那裡卻未必裝有 four-loops。一旦有代理人或別人向一個有詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>的專案提交程式碼，便用得著本篇，好讓穿牆<sup>[📚](../lexicon.md#牆 "wall")</sup>的匯入，或與詞條脫節的詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>，到此為止。

CI 能評斷什麼，取決於您在那裡安裝了什麼：

```mermaid
flowchart TD
  F{"CI 裡裝了 four-loops 嗎？"} -->|"是"| J{"也裝了 Java 和 Alloy 嗎？"}
  J -->|"是"| A["它評斷詞條、牆與論斷"]
  J -->|"否"| U["它評斷詞條和牆。有論斷而無錯誤時，論斷未決：狀態 3"]
  F -->|"否"| L{"哪種語言？"}
  L -->|"Python"| I["由 import-linter 評斷牆"]
  L -->|"Rust 或 Clojure"| N["CI 什麼也不評斷，由您的機器來"]
```

## 加入專案自身的檢查

在檢查專案一切事項的那道命令裡，添上一行。`four-loops init` 給新專案的 `Makefile` 已有這一行；若專案既有程式碼，它便把這一行印出來。以 `make` 為例：

```make
check:
	@if command -v four-loops >/dev/null; then four-loops check; else echo "four-loops is not installed: entries and walls not checked"; fi
```

在您的機器上，`make check` 的末尾如今便是對各個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的判定：

```console
$ make check
claims: 11 of 11 checks passed in ...
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

在沒有 four-loops 的機器上，例如 CI 的機器，或只給您寄來一份修補檔（patch）的人的機器，它會照實說明，然後通過：

```console
$ make check
four-loops is not installed: entries and walls not checked
```

<details><summary>您的專案要求每個檔案都有一行授權聲明</summary>

在 `four-loops.toml` 裡，把它放在最上方，作為註解：`# SPDX-License-Identifier: MIT`。要求這一行的檢查，請把 `.four-loops/` 排除在外：那裡只有 four-loops 寫入，這一行它不會保留。

</details>

## 選定什麼使建置失敗

讓腳本讀結束狀態，不要讀文字：

| 狀態 | 含義 | 建置 |
|---|---|---|
| 0 | 通過，即便有什麼在等候負責人 | 繼續 |
| 1 | 有錯誤須修復 | 失敗 |
| 2 | 檢查無法執行：這個資料夾及其上層沒有 `four-loops.toml`，或者設定無法解讀 | 失敗 |
| 3 | 未決：有論斷，卻沒有 Alloy 來檢驗，或者時間不夠 | 由您選定 |

- **等候點頭的詞條，從不使建置失敗**。負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>睡著，代理人照樣可以把工作做完。
- **若只想放過未決的論斷**<sup>[📚](../lexicon.md#論斷 "claim")</sup>，別的一概不放過，而 CI 有 four-loops、卻沒有 Java 和 Alloy，請寫 `four-loops check || [ $? -eq 3 ]`。

## 沒有 four-loops 時在 CI 中檢查牆

在 Python 裡，讓 CI 安裝 [import-linter](https://import-linter.readthedocs.io)，並對 `four-loops page` 寫在 `.four-loops/walls/` 裡的檔案執行它；此處的套件放在 `src/` 裡：

```console
$ pip install import-linter
$ PYTHONPATH=src lint-imports .four-loops/walls/import-linter.ini
...
Contracts: 8 kept, 0 broken.
```

- **提交之前執行 `four-loops page`，並把那個檔案與其餘的一同提交**。`check` 只會附註那個檔案已經脫節，而 CI 便會依照從前的牆來評斷。
- **它看到的比 `four-loops check` [略少一些](../reference/walls.md#沒有-four-loops-的伺服器上的牆)**；在您的機器上，仍以後者為準。

Rust 沒有這樣的檔案：要在 CI 中檢查牆，請在那裡安裝 four-loops。

## 每次提交之前檢查

把掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>放進一個由專案保存的檔案，即 `.githooks/pre-commit`：

```sh
#!/bin/sh
# Before each commit: the concepts' entries, claims and walls, where four-loops is installed.
if command -v four-loops >/dev/null; then
    four-loops check
else
    echo "four-loops is not installed: entries and walls not checked"
fi
```

然後使它可執行，並告訴 git 它在哪裡。每份複製（clone）下來的儲存庫，都須執行一次第二行：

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

- **若沒有論斷改動過，它只需幾分之一秒**，因為那時不會啟動 Alloy。
- **它讀的是資料夾裡的檔案，而不是暫存的版本**：您沒有放進這次提交的檔案若有錯誤，也會把提交攔下。

## 另見

- [命令](../reference/commands.md#結束狀態)：結束狀態的完整說明。
- [修復穿牆的匯入](mend-an-import-that-crosses-a-wall.md)。
- [讓 Alloy 更快](speed-up-alloy.md)：若論斷改動之後檢驗緩慢。

<!-- translates 568bc2312b90473ee5fa00f2a9bba20f451e0406 -->
