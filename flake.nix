# SPDX-License-Identifier: EUPL-1.2
{
  description = "Development shell of four-loops";

  inputs = {
    # The pin of static-sql-lineage, which has Alloy 6.2.0 and a JDK 21.
    nixpkgs.url = "github:NixOS/nixpkgs/31ecbaca1bdefa45dffc409f0250bd8039ea0010";
  };

  outputs = { nixpkgs, ... }:
    let
      # No C compiler wrapper: it splits a project path that holds a space.
      # Linking, and tree-sitter's C sources, use the cc on PATH.
      shell = pkgs: pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo pkgs.rustc pkgs.clippy pkgs.rustfmt pkgs.git pkgs.gnumake
          # The tests give `four-loops` a terminal with it, as the owner has.
          pkgs.python3
          # Alloy runs on the JVM: four-loops compiles its runner with this JDK's javac.
          pkgs.jdk21_headless
          # The tests of the project that `four-loops init clojure` gives run on it.
          pkgs.clojure
          # To search and rewrite the source by its structure.
          pkgs.ast-grep
          # To read the workflow of GitHub.
          pkgs.actionlint
          # To judge the tests (mutants, run by nextest) and to measure time: `make check` uses
          # none of them.
          pkgs.cargo-mutants pkgs.cargo-nextest pkgs.hyperfine
        ] ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
          # To measure memory; they work on Linux only.
          pkgs.heaptrack pkgs.valgrind
        ];
        # The jar that four-loops drives, found without any setting.
        FOUR_LOOPS_ALLOY_JAR = "${pkgs.alloy6}/share/alloy/alloy6.jar";
        JAVA_HOME = "${pkgs.jdk21_headless}";
        # The optimised solver of these sources, in the user's cache, once
        # `make natives` has built it (scripts/build-native-solvers.sh --where). A value
        # outside that cache is the user's and kept; outside four-loops, nothing is said.
        shellHook = ''
          natives="''${XDG_CACHE_HOME:-$HOME/.cache}/four-loops/natives/"
          case "''${FOUR_LOOPS_ALLOY_NATIVE:-$natives}" in
            "$natives"*)
              root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
              if folder="$("$root/scripts/build-native-solvers.sh" --where 2>/dev/null)"; then
                if [ -f "$folder/SOURCES" ]; then
                  export FOUR_LOOPS_ALLOY_NATIVE="$folder"
                else
                  unset FOUR_LOOPS_ALLOY_NATIVE
                  echo "four-loops: Alloy's optimised solver is not built for these sources;" \
                    "make natives builds it, several times faster on large claims; then enter the shell again." >&2
                fi
              fi
              ;;
          esac
          unset natives root folder
        '';
      };
      # The shell of `make book`, apart from the everyday one, which it would weigh down:
      # Quarto without the R and the Python that it runs in documents, for none here does.
      book = pkgs: pkgs.mkShellNoCC {
        packages = [ pkgs.lychee pkgs.python3 (pkgs.quarto.override { rWrapper = null; python3 = null; }) ];
        BOOK_FONTS = pkgs.runCommand "book-fonts" { } ''
          mkdir $out
          cp "${pkgs.literata}/share/fonts/truetype/Literata[opsz,wght].ttf" $out/Literata.ttf
          cp "${pkgs.literata}/share/fonts/truetype/Literata-Italic[opsz,wght].ttf" $out/Literata-Italic.ttf
          cp ${pkgs.source-sans}/share/fonts/truetype/SourceSans3VF-Upright.ttf $out/SourceSans3.ttf
          cp "${pkgs.jetbrains-mono}/share/fonts/truetype/JetBrainsMono[wght].ttf" $out/JetBrainsMono.ttf
        '';
      };
      shells = pkgs: { default = shell pkgs; book = book pkgs; };
    in
    {
      devShells.x86_64-linux = shells nixpkgs.legacyPackages.x86_64-linux;
      devShells.aarch64-darwin = shells nixpkgs.legacyPackages.aarch64-darwin;
    };
}
