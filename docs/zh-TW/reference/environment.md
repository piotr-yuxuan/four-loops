# 環境

four-loops 讀取下列變數。本儲存庫的 `nix develop` 設定前兩個，並在 `make natives` 依其原始碼建置好求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>之後，設定 `FOUR_LOOPS_ALLOY_NATIVE`。在該 shell 之外，只要 Alloy 位於[執行檔旁邊](#到哪裡找-alloy)，不論是按安裝指南放在那裡，還是由 `make install` 連結，這些變數便一個也不需要。

| 變數 | 何者需要 | 含義 |
|---|---|---|
| `FOUR_LOOPS_ALLOY_JAR` | `check`、`accept` 和 `question ask --claim`，在有[論斷](claims.md)時 | Alloy 6.2 的 jar，例如 nixpkgs 的 `alloy6` 中的 `.../share/alloy/alloy6.jar`。 |
| `JAVA_HOME` | 同上三者 | JDK 17 或更新版本：four-loops 用其中的 `javac` 編譯自己的執行器。 |
| `LD_LIBRARY_PATH` | 某些 JDK 上的原生求解器 | Alloy 的 JNI 求解器連結 `libstdc++`。nixpkgs 的 JDK 21 自己找得到它；其他的，例如 NixOS 上的 Temurin，需要在此給出它的資料夾。 |
| `FOUR_LOOPS_ALLOY_NATIVE` | 更快的求解 | 一個資料夾，內有以最佳化方式建置的 `libminisat.so`，如 `scripts/build-native-solvers.sh` 所建置的。它若存在，便取代 jar 內建的那一份，後者編譯時未經最佳化。在 four-loops 的儲存庫裡，`make natives` 把它建置到使用者快取中與其原始碼對應的資料夾 `~/.cache/four-loops/natives/<key>`，`nix develop` 則把此變數設為該資料夾（[讓 Alloy 更快](../how-to/speed-up-alloy.md)）。 |
| `FOUR_LOOPS_CACHE` | 同上三者 | 存放編譯好的執行器和論斷判定的資料夾，所有專案和工作樹共用它。未設定時，為 `XDG_CACHE_HOME` 中的 `four-loops/`，否則為 `~/.cache/` 中的。 |
| `XDG_DATA_HOME` | 同上三者 | 使用者的資料資料夾，存放下文所說的連結。其中沒有的，到 `~/.local/share/` 裡去找。 |
| `CLAUDE_CODE_SESSION_ID` | 除 `hook` 之外，每條往[紀事](journal.md#一行)裡添一行的命令；`hook` 由 Claude Code 告知工作階段，未獲告知時才讀取此變數 | 該行所指名的 Claude Code 工作階段。Claude Code 在其 shell 中設定它。 |

`XDG_DATA_HOME` 和 `XDG_CACHE_HOME` 只有是絕對路徑時才算數。空的變數視同未設定。

## 到哪裡找 Alloy

三樣東西各自尋找，依此次序：

1. 其變數所指名的；
2. [安裝指南](../how-to/install-four-loops.md)或 `make install` 放在 `four-loops/` 裡的檔案或連結，它位於 `XDG_DATA_HOME` 所指名的資料夾中；
3. 若那個資料夾裡沒有這樣的連結，或連結所指落空，則為 `~/.local/share/four-loops/` 裡的連結。因此，即使專案自己的 shell 把 `XDG_DATA_HOME` 設為專案的某個資料夾，而 `make install` 把連結建在使用者的家目錄裡，也照樣找得到 Alloy。

| 何物 | 變數 | 連結 |
|---|---|---|
| Alloy 的 jar | `FOUR_LOOPS_ALLOY_JAR` | `alloy`，其中的 `share/alloy/alloy6.jar` 就是該 jar |
| JDK | `JAVA_HOME` | `jdk` |
| 最佳化過的求解器 | `FOUR_LOOPS_ALLOY_NATIVE` | `natives`；兩者皆無時，執行 jar 內建的，速度較慢 |

`java` 從不取自 `PATH`：求解器需要能夠載入它們的 JDK。變數若指名了並不存在的東西，會加以說明，且不改試其連結。快取中儲存的判定，屬於連結所指的 jar 和求解器，因此重新 `make install` 之後，絕不會以另一個 Alloy 的判定作答。

沒有 Alloy 可問時，論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>沒有判定，`check` 說 `undecided`（未決；見[結束狀態](commands.md#結束狀態)）；`FOUR_LOOPS_ALLOY_NATIVE` 所指名的若不是現有的資料夾，也按此論處，不是 Alloy 6.2 的 jar 和低於 17 的 JDK 亦然。不論有多少概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，原因只說一次。它指名該變數和找過的每個資料夾；若是執行器無法編譯，則同時指名 JDK 和 jar，並附上 `javac` 的第一個錯誤：

```text
FOUR_LOOPS_ALLOY_JAR does not name the Alloy 6.2 jar, and `make install` of four-loops has linked none in /home/me/groceries/.data/four-loops or in /home/me/.local/share/four-loops
/opt/jdk-11/bin/javac cannot compile the runner against /opt/alloy6.jar; four-loops needs a JDK 17 or later and the jar of Alloy 6.2: release version 17 not supported
```

詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>照樣檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>；沒有論斷的專案，以上一概不需要。

原生求解器無法載入時，例如缺少 `LD_LIBRARY_PATH`，便由 SAT4J 代為執行，並有一則附註指出此事。它的判定不予儲存，好讓原生求解器一旦能夠載入便由它執行：在那之前，每次檢驗論斷都重新詢問 Alloy。[設定](settings.md)中的 `solver = "sat4j"` 要的則是 SAT4J 本身，其判定予以儲存，也沒有附註。

Alloy 的家目錄和暫存檔，以及 Java 崩潰時的報告，都放進資料夾 `runner-...`，每次檢查在快取之下建立它，結束時移除。檢查若遭強行終止，會把它留在那裡：可以刪去。

<!-- translates 2006439e0cc039f3fd0b9c7c22dd1230f983606a -->
