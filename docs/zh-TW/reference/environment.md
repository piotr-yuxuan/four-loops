# 環境

four-loops 讀取下列變數。前兩個由本儲存庫的 `nix develop` 設定；`make natives` 依儲存庫的原始碼建置好求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>之後，`FOUR_LOOPS_ALLOY_NATIVE` 也由它設定。出了這個 shell，只要 Alloy 就在[執行檔旁邊](#到哪裡找-alloy)，不論是照安裝指南放的，還是由 `make install` 連結的，這些變數便一個也不需要。

| 變數 | 誰需要 | 含義 |
|---|---|---|
| `FOUR_LOOPS_ALLOY_JAR` | 有[論斷](claims.md)時的 `check`、`accept` 和 `question ask --claim` | Alloy 6.2 的 jar，例如 nixpkgs 的 `alloy6` 裡的 `.../share/alloy/alloy6.jar`。 |
| `JAVA_HOME` | 同上三者 | JDK 17 或更新版本：four-loops 用其中的 `javac` 編譯自己的執行器。 |
| `LD_LIBRARY_PATH` | 某些 JDK 上的原生求解器 | Alloy 的 JNI 求解器連結 `libstdc++`。nixpkgs 的 JDK 21 自己找得到；別的 JDK，例如 NixOS 上的 Temurin，須在此寫明這個函式庫所在的資料夾。 |
| `FOUR_LOOPS_ALLOY_NATIVE` | 想要更快的求解 | 放著 `libminisat.so` 的資料夾，這個函式庫須以最佳化方式建置，如 `scripts/build-native-solvers.sh` 所做的那樣。有了它，便不用 jar 內建的那一份：內建的編譯時未經最佳化。在 four-loops 的儲存庫裡，`make natives` 把它建置到使用者的快取中，放進與原始碼對應的資料夾 `~/.cache/four-loops/natives/<key>`，`nix develop` 再把此變數設為該資料夾（[給 Alloy 提速](../how-to/speed-up-alloy.md)）。 |
| `FOUR_LOOPS_CACHE` | 同上三者 | 存放編譯好的執行器和論斷判定的資料夾，供所有專案和工作樹共用。未設定時，用 `XDG_CACHE_HOME` 裡的 `four-loops/`；連 `XDG_CACHE_HOME` 也沒有，便用 `~/.cache/` 裡的。 |
| `XDG_DATA_HOME` | 同上三者 | 使用者的資料資料夾，下文所說的連結就放在這裡。這裡沒有的，到 `~/.local/share/` 去找。 |
| `CLAUDE_CODE_SESSION_ID` | 除 `hook` 之外，凡往[紀事](journal.md#一行)裡添行的命令；`hook` 的工作階段由 Claude Code 告知，未獲告知時才讀取此變數 | 寫在該行裡的 Claude Code 工作階段。由 Claude Code 在自己的 shell 裡設定。 |

`XDG_DATA_HOME` 和 `XDG_CACHE_HOME` 須是絕對路徑，否則不算。變數為空，視同未設定。

## 到哪裡找 Alloy

三樣東西分別尋找，次序如下：

1. 對應的變數所指的；
2. `XDG_DATA_HOME` 所指的資料夾中，照[安裝指南](../how-to/install-four-loops.md)或由 `make install` 放進 `four-loops/` 的檔案或連結；
3. 那裡若沒有這樣的連結，或連結所指落空，便用 `~/.local/share/four-loops/` 裡的連結。所以，即使專案自己的 shell 把 `XDG_DATA_HOME` 設為專案裡的資料夾，`make install` 卻把連結建在家目錄裡，也照樣找得到 Alloy。

| 所找的東西 | 變數 | 連結 |
|---|---|---|
| Alloy 的 jar | `FOUR_LOOPS_ALLOY_JAR` | `alloy`，其中的 `share/alloy/alloy6.jar` 就是該 jar |
| JDK | `JAVA_HOME` | `jdk` |
| 最佳化過的求解器 | `FOUR_LOOPS_ALLOY_NATIVE` | `natives`；兩者皆無時，執行 jar 內建的，速度較慢 |

求解器要用載入得了它們的 JDK，所以 `java` 從不取自 `PATH`。變數所指的東西若不存在，工具會說明，並不轉而去試連結。快取裡保存的判定，屬於連結所指的那個 jar 和那個求解器，所以重新 `make install` 之後，絕不會拿另一個 Alloy 的判定來作答。

沒有 Alloy 可問，論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>便沒有判定，`check` 報 `undecided`（未決；見[結束狀態](commands.md#結束狀態)）；`FOUR_LOOPS_ALLOY_NATIVE` 所指的資料夾不存在，jar 不是 Alloy 6.2 的，或 JDK 低於 17，也都算沒有 Alloy 可問。概念<sup>[📚](../lexicon.md#概念 "concept")</sup>再多，原因也只說一次，寫出該變數和找過的每個資料夾；若是執行器無法編譯，則把 JDK 和 jar 一併寫出，附上 `javac` 的第一個錯誤：

```text
FOUR_LOOPS_ALLOY_JAR does not name the Alloy 6.2 jar, and `make install` of four-loops has linked none in /home/me/groceries/.data/four-loops or in /home/me/.local/share/four-loops
/opt/jdk-11/bin/javac cannot compile the runner against /opt/alloy6.jar; four-loops needs a JDK 17 or later and the jar of Alloy 6.2: release version 17 not supported
```

詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>照樣檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>；沒有論斷的專案，以上一概不需要。

原生求解器若無法載入，例如缺了 `LD_LIBRARY_PATH`，便由 SAT4J 代為執行，並以一則附註說明。這時 SAT4J 的判定不保存，好讓原生求解器一能載入便用上：在那之前，每次檢驗論斷都要重新詢問 Alloy。[設定](settings.md)中若寫明 `solver = "sat4j"`，要的便是 SAT4J 本身，判定照常保存，也沒有附註。

Alloy 的家目錄和暫存檔，以及 Java 崩潰時的報告，都放進資料夾 `runner-...`：每次檢查都在快取之下新建一個，結束時移除。檢查若遭強行終止，資料夾便留在那裡，可以刪去。

<!-- translates 2006439e0cc039f3fd0b9c7c22dd1230f983606a -->
