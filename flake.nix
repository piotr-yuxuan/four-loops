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
        # The optimised native solvers, once `make natives` has built them.
        shellHook = ''
          if [ -z "''${FOUR_LOOPS_ALLOY_NATIVE:-}" ] && [ -f "$PWD/target/alloy-native/SOURCES" ]; then
            export FOUR_LOOPS_ALLOY_NATIVE="$PWD/target/alloy-native"
          fi
        '';
      };
    in
    {
      devShells.x86_64-linux.default = shell nixpkgs.legacyPackages.x86_64-linux;
      devShells.aarch64-darwin.default = shell nixpkgs.legacyPackages.aarch64-darwin;
    };
}
