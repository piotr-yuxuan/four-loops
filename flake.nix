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
          # scripts/bench.py, and its doctest that `make check` runs.
          pkgs.python3
          # Alloy runs on the JVM: four-loops compiles its runner with this JDK's javac.
          pkgs.jdk21_headless
        ];
        # The jar that four-loops drives, found without any setting.
        FOUR_LOOPS_ALLOY_JAR = "${pkgs.alloy6}/share/alloy/alloy6.jar";
        JAVA_HOME = "${pkgs.jdk21_headless}";
        # The JNI solvers bundled in the jar, MiniSat and Glucose, link libstdc++.
        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [ pkgs.stdenv.cc.cc.lib ];
        # The optimised native solvers of these sources, in the user's cache, once
        # `make natives` has built them (scripts/build-native-solvers.sh --where). A value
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
                  echo "four-loops: Alloy's optimised solvers are not built for these sources;" \
                    "make natives builds them, several times faster; then enter the shell again." >&2
                fi
              fi
              ;;
          esac
          unset natives root folder
        '';
      };
    in
    {
      devShells.x86_64-linux.default = shell nixpkgs.legacyPackages.x86_64-linux;
      devShells.aarch64-darwin.default = shell nixpkgs.legacyPackages.aarch64-darwin;
    };
}
