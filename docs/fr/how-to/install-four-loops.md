# Installer four-loops

Une seule commande met `four-loops` sur une machine qui fonctionne sous Linux ou macOS. Si votre projet doit [énoncer des assertions](state-a-claim.md), que vérifie Alloy, deux commandes de plus lui donnent Alloy. Vous n’avez besoin ni de Nix ni d’un clone du dépôt.

```mermaid
flowchart TD
    machine{"Quelle machine ?"}
    machine -->|"Linux sur x86-64, ou macOS sur les puces d’Apple"| binary["Télécharger le programme"]
    machine -->|"un autre processeur"| source["Le construire avec Rust"]
    binary --> claims{"Énoncerez-vous des assertions ?"}
    source --> claims
    claims -->|"non"| done["Rien de plus à installer"]
    claims -->|"oui"| alloy["Lui donner un JDK et Alloy"]
```

## Obtenir le programme

### Avec cargo

four-loops est sur [crates.io](https://crates.io/crates/four-loops). Avec [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall), téléchargez le programme prêt à l’emploi, sous Linux avec un processeur x86-64 ou sous macOS avec une puce d’Apple :

```sh
cargo binstall four-loops
```

Ou bien construisez-le, sur n’importe quel processeur, avec Rust 1.99 ou une version ultérieure et un compilateur C :

```sh
cargo install --locked four-loops
```

Chacune de ces deux commandes dépose un seul fichier dans `~/.cargo/bin`, qui est dans votre `PATH` si vous avez installé Rust avec rustup.

### Sans cargo

Chaque [version publiée](https://github.com/piotr-yuxuan/four-loops/releases/latest) contient le programme prêt à l’emploi pour ces deux mêmes machines. Sous Linux, avec un processeur x86-64 :

```sh
mkdir -p ~/.local/bin
curl -fsSL https://github.com/piotr-yuxuan/four-loops/releases/latest/download/four-loops-x86_64-unknown-linux-musl.tar.gz | tar -xz -C ~/.local/bin four-loops
```

Sous macOS, avec une puce d’Apple :

```sh
mkdir -p ~/.local/bin
curl -fsSL https://github.com/piotr-yuxuan/four-loops/releases/latest/download/four-loops-aarch64-apple-darwin.tar.gz | tar -xz -C ~/.local/bin four-loops
```

Le programme tient en un seul fichier, `~/.local/bin/four-loops`. Son dossier doit être dans votre `PATH`, où Claude Code le cherche aussi. Si votre shell ne trouve pas `four-loops`, ajoutez cette ligne à sa configuration, puis ouvrez un nouveau terminal :

```sh
export PATH="$HOME/.local/bin:$PATH"
```

Sous Linux, le programme est statique, de sorte qu’il ne dépend pas de la bibliothèque C de votre distribution. Sous macOS, téléchargez-le dans un terminal, comme ci-dessus : le système bloque un programme non signé qu’un navigateur a téléchargé. Il n’y a pas de programme pour Windows et la crate ne s’y construit pas.

### D’autres moyens de l’obtenir

- **Le dernier commit de `main`**, avant qu’il ne soit publié, avec Rust et un compilateur C comme ci-dessus :

  ```sh
  cargo install --locked --git https://github.com/piotr-yuxuan/four-loops
  ```

- **Avec [Nix](https://nixos.org)**, depuis un clone. Le shell du dépôt apporte Rust, un JDK et Alloy, si bien que ce que demande la section suivante est déjà fait :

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

  `make natives` est facultatif. Cette commande construit un solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> optimisé pour Alloy, sous Linux, en une minute environ, une fois pour chaque machine ; la vérification de grandes assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> en devient plusieurs fois plus rapide ([accélérer Alloy](speed-up-alloy.md)).

  `make install` remplace le `four-loops` qui vient en premier dans votre `PATH` ou, à défaut, le met dans `~/.cargo/bin`. Cette commande place aussi des liens vers Alloy, un JDK et ce solveur dans `~/.local/share/four-loops/`, où le ramasse-miettes de Nix ne les emporte pas, puis vérifie les assertions d’un nouveau projet. Si vous avez donné son Alloy à four-loops par la section suivante, supprimez d’abord ce dossier : Nix ne remplace pas ce qu’il n’a pas lié.

## Lui donner Alloy, si vous énoncez des assertions

four-loops interroge Alloy sur les assertions d’un projet et n’a besoin de Java pour rien d’autre. Les mots, la page des mots, les cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup> et le guichet<sup>[📚](../lexicon.md#guichet "hook")</sup> (*hook*) s’en passent. Si c’est là tout ce que vous voulez, passez à [Voir qu’il fonctionne](#voir-quil-fonctionne).

1. Ayez un JDK de version 17 ou ultérieure. Si `javac -version` n’en nomme aucun, installez-le, par exemple avec `sudo apt install openjdk-21-jdk-headless` sous Ubuntu, `sudo apt install openjdk-17-jdk-headless` sous Debian 12 ou `brew install --cask temurin` sous macOS. Java seul, sans `javac`, ne suffit pas.

2. Téléchargez Alloy 6.2, qui pèse 21 Mo, à l’endroit où four-loops le cherche :

   ```sh
   curl -fsSL --create-dirs -o ~/.local/share/four-loops/alloy/share/alloy/alloy6.jar https://github.com/AlloyTools/org.alloytools.alloy/releases/download/v6.2.0/org.alloytools.alloy.dist.jar
   ```

3. Placez à côté un lien vers votre JDK :

   ```sh
   ln -sfn "$(javac -J-XshowSettings:properties -version 2>&1 | sed -n 's/^ *java.home = //p')" ~/.local/share/four-loops/jdk
   ```

Pour être sûr du fichier que la deuxième étape a téléchargé, comparez son empreinte<sup>[📚](../lexicon.md#empreinte "digest")</sup>, que donnent `sha256sum` sous Linux et `shasum -a 256` sous macOS, avec `6b8c1cb5bc93bedfc7c61435c4e1ab6e688a242dc702a394628d9a9801edb78d`.

Une variable passe avant ces deux emplacements : si `JAVA_HOME` est définie, elle doit nommer un JDK de version 17 ou ultérieure et la troisième étape devient facultative. [Environnement](../reference/environment.md) énumère toutes les variables, parmi lesquelles celle qui nomme un autre Alloy.

## Voir qu’il fonctionne

```console
$ four-loops --version
four-loops 0.2.0
```

Si vous lui avez donné Alloy, faites-lui contrôler<sup>[📚](../lexicon.md#contrôle "check")</sup> l’exemple d’un nouveau projet, dans un dossier à part :

```console
$ cd "$(mktemp -d)"
$ four-loops init rust
$ four-loops check
...
claims: 14 of 14 checks passed in ...
...
```

Si la dernière commande dit que les assertions sont `undecided` (indécises), elle nomme ce qu’elle n’a pas trouvé, le jar d’Alloy ou un JDK. Où elle propose `make install`, qui vaut pour un clone, faites l’étape ci-dessus qui donne ce qui manque.

## Lui donner ensuite un projet

Pour l’apprendre d’abord sur un exemple, suivez une leçon : [Un nouveau projet en Python](../tutorials/a-new-project-in-python.md) ou [Un projet existant en Rust](../tutorials/an-existing-project-in-rust.md).

Pour un projet à vous, allez dans le dossier qui en est, ou en sera, la racine et nommez son langage, `rust` ou `python` :

```console
$ cd ~/groceries
$ four-loops init rust
```

Le projet peut être neuf ou avoir des années de code : `init` ne remplace aucun fichier. Elle dit ce qu’il est advenu de chacun, puis ce qu’il vous reste à faire. [Le gabarit](../reference/template.md) énumère les fichiers, parmi lesquels les réglages qui installent [le guichet](../reference/hook.md) dans Claude Code et par lesquels vous seul changez le sens d’un concept<sup>[📚](../lexicon.md#concept "concept")</sup>.

Lancez ensuite Claude Code dans ce dossier et demandez la compétence `concept-design`, qui vous conduit aux [concepts propres du projet](find-a-projects-concepts.md).

Si vous voulez les mots du projet et rien d’autre de four-loops, [prenez plutôt les mots seuls](take-the-words-alone.md).

## Le mettre à jour ou le retirer

Pour le mettre à jour, relancez la commande par laquelle vous l’avez obtenu ; dans un clone, lancez `git pull`, puis `make install`. Ensuite, [mettez à jour ce que donna `init`](update-what-init-gave.md) dans chaque projet.

Pour le retirer, supprimez le programme et les deux dossiers qui contiennent Alloy et les verdicts :

```sh
rm "$(command -v four-loops)"
rm -rf ~/.local/share/four-loops ~/.cache/four-loops
```

Si c’est cargo qui l’a installé, lancez `cargo uninstall four-loops` au lieu de la première ligne.

<!-- translates d61a0439dcdbe075e1d95044f007f4b7a61a8b7e -->
