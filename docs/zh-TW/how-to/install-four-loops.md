# 安裝 four-loops

在 Linux 或 macOS 的機器上，一道命令便可裝好 `four-loops`。論斷由 Alloy 檢驗：您的專案若要[提出論斷](state-a-claim.md)，再用兩道命令裝上 Alloy 便是。Nix 用不著，儲存庫也不必複製（clone）。

```mermaid
flowchart TD
    machine{"什麼機器？"}
    machine -->|"x86-64 上的 Linux，或 Apple 晶片上的 macOS"| binary["下載程式"]
    machine -->|"其他處理器"| source["用 Rust 編譯"]
    binary --> claims{"您要提出論斷嗎？"}
    source --> claims
    claims -->|"否"| done["不必再裝什麼"]
    claims -->|"是"| alloy["裝上 JDK 和 Alloy"]
```

## 取得程式

### 用 cargo

four-loops 已發布在 [crates.io](https://crates.io/crates/four-loops) 上。在使用 x86-64 處理器的 Linux 或 Apple 晶片的 macOS 上，可用 [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall) 下載現成的程式：

```sh
cargo binstall four-loops
```

或者自行編譯，任何處理器都行，須有 Rust 1.99 或更新版本，以及一個 C 編譯器：

```sh
cargo install --locked four-loops
```

兩種辦法都會在 `~/.cargo/bin` 裡放一個檔案；若您是用 rustup 安裝 Rust 的，這個資料夾已在您的 `PATH` 裡。

### 不用 cargo

每個[發布的版本](https://github.com/piotr-yuxuan/four-loops/releases/latest)都為同樣的兩種機器備有現成的程式。在使用 x86-64 處理器的 Linux 上：

```sh
mkdir -p ~/.local/bin
curl -fsSL https://github.com/piotr-yuxuan/four-loops/releases/latest/download/four-loops-x86_64-unknown-linux-musl.tar.gz | tar -xz -C ~/.local/bin four-loops
```

在 Apple 晶片的 macOS 上：

```sh
mkdir -p ~/.local/bin
curl -fsSL https://github.com/piotr-yuxuan/four-loops/releases/latest/download/four-loops-aarch64-apple-darwin.tar.gz | tar -xz -C ~/.local/bin four-loops
```

程式只有一個檔案，即 `~/.local/bin/four-loops`。所在的資料夾須列入您的 `PATH`，Claude Code 也到那裡去找。shell 若找不到 `four-loops`，請把這一行添進 shell 的設定檔，再開啟一個新終端機：

```sh
export PATH="$HOME/.local/bin:$PATH"
```

Linux 的程式是靜態連結的，不依賴發行版的 C 函式庫。在 macOS 上，請照上文在終端機裡下載：未簽署的程式若由瀏覽器下載，系統會攔下。Windows 沒有程式可用，crate 在那裡也無法編譯。

### 其他取得方式

- **`main` 上最新的提交**，不等發布便先取用；與上文一樣，須有 Rust 和 C 編譯器：

  ```sh
  cargo install --locked --git https://github.com/piotr-yuxuan/four-loops
  ```

- **用 [Nix](https://nixos.org)**，從複製下來的儲存庫裡安裝。儲存庫的 shell 帶有 Rust、JDK 和 Alloy，下一節的事便已替您辦妥：

  ```console
  $ git clone https://github.com/piotr-yuxuan/four-loops
  $ cd four-loops
  $ nix develop
  $ make natives
  $ make install
  ...
  linked: /home/me/.local/share/four-loops
  checked without a development shell: claims: 14 of 14 checks passed in 427 ms, minisat with optimised natives, ...
  ```

  `make natives` 可以省去。它在 Linux 上為 Alloy 建置一個最佳化過的求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>，約需一分鐘，每台機器只需一次；此後檢驗大型論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>，會快上好幾倍（[給 Alloy 提速](speed-up-alloy.md)）。

  `make install` 會替換您的 `PATH` 裡排在最前的 `four-loops`，若沒有，便放進 `~/.cargo/bin`。它還把 Alloy、JDK 和那個求解器連結到 `~/.local/share/four-loops/`，免得 Nix 當作垃圾回收，然後檢驗一個新專案的論斷。若您是照下一節給 four-loops 裝上 Alloy 的，請先刪去那個資料夾：不是 Nix 連結的東西，它不會替換。

## 要提出論斷，須裝上 Alloy

four-loops 拿專案的論斷去問 Alloy，除此之外都用不著 Java。詞語、詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>、牆<sup>[📚](../lexicon.md#牆 "wall")</sup>和掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>，沒有 Java 也照樣運作。若您要的只是這些，請直接[看看裝好了沒有](#看看裝好了沒有)。

1. 備好 17 或更新版本的 JDK。若 `javac -version` 說不出這樣的版本，請安裝，例如在 Ubuntu 上用 `sudo apt install openjdk-21-jdk-headless`，在 Debian 12 上用 `sudo apt install openjdk-17-jdk-headless`，在 macOS 上用 `brew install --cask temurin`。只有 Java 而沒有 `javac`，是不行的。

2. 把 Alloy 6.2（21 MB）下載到 four-loops 找得到的地方：

   ```sh
   curl -fsSL --create-dirs -o ~/.local/share/four-loops/alloy/share/alloy/alloy6.jar https://github.com/AlloyTools/org.alloytools.alloy/releases/download/v6.2.0/org.alloytools.alloy.dist.jar
   ```

3. 把您的 JDK 連結到旁邊：

   ```sh
   ln -sfn "$(javac -J-XshowSettings:properties -version 2>&1 | sed -n 's/^ *java.home = //p')" ~/.local/share/four-loops/jdk
   ```

若要確認第二步下載的檔案無誤，請將其指紋<sup>[📚](../lexicon.md#指紋 "digest")</sup>與 `6b8c1cb5bc93bedfc7c61435c4e1ab6e688a242dc702a394628d9a9801edb78d` 比對；在 Linux 上用 `sha256sum` 取得指紋，在 macOS 上用 `shasum -a 256`。

環境變數優先於這兩處：若設了 `JAVA_HOME`，必須指向 17 或更新版本的 JDK，第三步便可省去。[環境](../reference/environment.md)列出了全部變數，其中一個用來指定另一份 Alloy。

## 看看裝好了沒有

```console
$ four-loops --version
four-loops 0.2.0
```

若裝了 Alloy，請另開一個資料夾，用新專案附帶的範例檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>一遍：

```console
$ cd "$(mktemp -d)"
$ four-loops init rust
$ four-loops check
...
claims: 14 of 14 checks passed in ...
...
```

最後一道命令若說論斷是 `undecided`（未決），也會指出沒有找到什麼，是 Alloy 的 jar 還是 JDK。它若建議 `make install`，那是對複製下來的儲存庫說的；您請回到上文，缺哪一樣，便做裝那一樣的步驟。

## 接下來，用到專案上

若想先拿範例學起，請跟著教學做：[一個新的 Python 專案](../tutorials/a-new-project-in-python.md)，或[一個已有的 Rust 專案](../tutorials/an-existing-project-in-rust.md)。

若是您自己的專案，請進入專案的根目錄，或打算用作根目錄的資料夾，再指明語言，`rust`、`python` 或 `clojure`：

```console
$ cd ~/groceries
$ four-loops init rust
```

專案不論是新開的，還是已有多年的程式碼，`init` 都不取代任何檔案。它逐一說明對各個檔案做了什麼，再說明還有什麼要您來做。[範本](../reference/template.md)列出了這些檔案，其中的設定會在 Claude Code 裡裝上[掛鉤](../reference/hook.md)；有了掛鉤，概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的含義便只有您能改動。

然後在那個資料夾裡啟動 Claude Code，請它用技能 `concept-design`，帶您[找出專案的概念](find-a-projects-concepts.md)。

若您只要專案的詞語，不要 four-loops 的其他部分，請改看[只用詞語](take-the-words-alone.md)。

## 更新或解除安裝

要更新，當初用哪道命令取得程式，就再執行一遍；若是複製下來的儲存庫，先執行 `git pull`，再執行 `make install`。然後在每個專案裡[更新 `init` 給出的內容](update-what-init-gave.md)。

要解除安裝，請刪去程式，以及存放 Alloy 和判定的兩個資料夾：

```sh
rm "$(command -v four-loops)"
rm -rf ~/.local/share/four-loops ~/.cache/four-loops
```

若是用 cargo 安裝的，請用 `cargo uninstall four-loops` 代替第一行。

<!-- translates 0eebdd9ee047c47d0ef3d9a785f91cd2e5c95d57 -->
