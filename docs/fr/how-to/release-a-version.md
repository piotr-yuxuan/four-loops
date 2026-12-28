# Publier une version

Ce guide s’adresse à qui entretient four-loops. On y publie une version sur GitHub et sur crates.io, où [le guide d’installation](install-four-loops.md) envoie chacun prendre le programme. four-loops s’écrit dans un dépôt privé : c’est là que vous augmentez le numéro de version et poussez `main`. Chaque lundi, une exportation porte ce `main` dans le dépôt public, en un seul commit, avec une étiquette (*tag*) si la version est nouvelle. Un seul workflow, **CI/CD**, dans `.github/workflows/ci-cd.yml`, se charge alors de la publication sur GitHub. Vous publiez enfin la crate.

## Augmenter le numéro de version

1. Inscrivez la nouvelle version, par exemple `0.3.0`, dans `Cargo.toml` et dans le guide d’installation, sous *Vérifier qu’il fonctionne* (*See that it works*). Un test compare les deux.

2. Faites-la reporter par cargo dans `Cargo.lock`, puis lancez les contrôles :

   ```console
   $ nix develop
   $ cargo update --workspace
   $ make check
   ```

3. Remettez les traductions à jour. `make book` nomme chaque page qui a changé depuis sa traduction, avec la commande qui montre le changement ; en attendant, le livre en avertit ses lecteurs.

4. Validez le tout et poussez `main` dans le dépôt privé.

Une fois l’exportation faite et l’exécution qu’elle lance terminée, la nouvelle version figure parmi [les publications](https://github.com/piotr-yuxuan/four-loops/releases), sur l’étiquette du même nom. Ses notes renvoient aux changements survenus depuis la publication précédente.

On ne publie une version qu’une fois, sur le commit qui porte son étiquette, laquelle ne bouge plus. Qu’un contrôle échoue sur ce commit, et rien n’est publié : le numéro est perdu. Corrigez la faute, puis augmentez de nouveau le numéro. Le cas devrait être rare, puisque l’exportation ne prend qu’un commit dont les contrôles ont réussi dans le dépôt privé.

## Publier la crate

Attendez que la publication soit sur GitHub, puisque `cargo binstall` y prend le programme.

1. Partez d’un clone neuf du dépôt public, à la version publiée, puisque la crate conserve l’empreinte du commit dont elle est issue. Le shell fournit Rust ; la construction a aussi besoin du compilateur C de votre machine :

   ```console
   $ git clone --branch 0.3.0 https://github.com/piotr-yuxuan/four-loops four-loops-0.3.0
   $ cd four-loops-0.3.0
   $ nix develop
   ```

2. Identifiez-vous, la première fois, avec un jeton pris dans [votre compte sur crates.io](https://crates.io/settings/tokens) :

   ```console
   $ cargo login
   ```

3. Lisez la liste de ce que contient la crate. Il y figure les sources et ce qu’elles embarquent, selon l’`include` de `Cargo.toml`, mais aucune page de `docs/` :

   ```console
   $ cargo package --list
   ```

4. Publiez-la. Cargo construit d’abord le programme à partir de la seule crate :

   ```console
   $ cargo publish --locked
   ```

**Une version publiée sur crates.io y reste à jamais.** `cargo yank --version 0.3.0 four-loops` empêche les nouveaux projets de prendre une version fautive, mais ne supprime rien.

## Publier la première version

GitHub ne lance aucune exécution quand un dépôt privé devient public. La première publication attend donc une exécution que vous lancez vous-même :

1. Tant que le dépôt public ne l’est pas encore, poussez-y son premier `main`, avec l’étiquette de sa version, et attendez que l’exécution soit au vert sous Linux et sous macOS. Elle ne publie rien.
2. Rendez le dépôt public.
3. Activez GitHub Pages, une fois pour toutes : ouvrez **Settings**, **Pages** et choisissez **GitHub Actions** pour source. Dès l’exécution suivante, chaque push sur `main` qui réussit met la documentation en ligne, sous forme de livre, à l’adresse <https://piotr-yuxuan.github.io/four-loops/>.
4. Ouvrez **Actions**, **CI/CD**, **Run workflow**, sur `main`. Ou bien, dans un terminal :

   ```console
   $ gh workflow run ci-cd.yml --ref main
   ```

5. Une fois la publication en ligne, [publiez la crate](#publier-la-crate).
6. Suivez le guide d’installation, avec cargo et sans lui, sur une machine sous Linux et sur une autre sous macOS.

## Savoir ce que lance un push

| Tâche | Ce qu’elle fait | Quand |
|---|---|---|
| `check` | `make check` dans `nix develop`, sous Linux et sous macOS | à chaque push sur n’importe quelle branche et pour une pull request venue d’un fork |
| `build` | le programme pour Linux et pour macOS, et la crate, à partir de laquelle cargo construit de nouveau le programme ; la tâche suit ensuite avec chaque programme le guide d’installation et contrôle les assertions d’un nouveau projet | de même |
| `book` | la documentation sous forme de livre en quatre langues, par `make book`, qui refuse un lien rompu et une page que le livre n’énumère pas | de même |
| `release` | la publication, avec les deux archives, là où le commit porte l’étiquette de sa version | sur `main` du dépôt public, une fois que `check` et `build` ont réussi |
| `pages` | le livre sur GitHub Pages | sur `main` du dépôt public, une fois que `check` et `book` ont réussi |

- **Les exécutions du dépôt privé se paient.** GitHub les décompte de l’usage compris dans votre compte. En décembre 2026, [une minute coûte](https://docs.github.com/en/billing/reference/actions-runner-pricing) 0,006 dollar sous Linux et 0,062 sous macOS. Les exécutions d’un dépôt public sont gratuites.
- **Un fork ne publie rien**, non plus qu’une pull request.
- **Un second push sur `main` attend la fin de la première exécution**, afin qu’aucune publication ne soit interrompue.

## Quand une exécution échoue

| Ce que vous voyez | Que faire |
|---|---|
| `check` ou `build` a échoué | Corrigez ; rien n’a été publié. Si le commit portait l’étiquette de sa version, augmentez aussi le numéro : celui-là est perdu. |
| `check` a échoué sur un test de `tests/claims.rs`, alors qu’il réussissait auparavant | Lancez de nouveau la tâche qui a échoué : certains de ces tests accordent une seconde à Alloy, qui peut la dépasser quand la machine de GitHub est surchargée. |
| `release` ou `pages` a échoué parce que GitHub n’a pas répondu | Lancez de nouveau la tâche qui a échoué, dans la page de l’exécution. |
| `book` a échoué | Corrigez le lien ou la liste que la tâche nomme et attendez la prochaine exportation. La publication n’attend pas cette tâche et le livre précédent reste en place. |
| `pages` a échoué et Pages n’est pas activé | Activez-le, puis lancez une nouvelle exécution, le tout comme [pour la première version](#publier-la-première-version). |
| `release` dit que l’étiquette n’est pas sur ce commit | Rien, à moins que vous n’ayez voulu publier : augmentez alors le numéro de version. L’ancien reste pris par son étiquette, même une fois la publication supprimée. |
| Le programme publié est fautif | Corrigez-le et publiez une version supérieure. Laissez la fautive en place, marquée comme préversion (*pre-release*), afin que `latest` mène ailleurs, et retirez sa crate (*yank*). |

<!-- translates 5f5df9ec81ade5eaf4fd74f900a222a16665737b -->
