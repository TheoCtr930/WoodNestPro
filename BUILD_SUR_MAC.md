# Construire WoodNest Pro sur macOS

## Important
Ce ZIP est le **projet source Rust**, pas le ZIP installable SolidCraft. Il faut d'abord récupérer le WIT et le CLI correspondant exactement à votre build SolidCraft 0.70.0. La version publique consultable du dépôt SolidCraft et le template communautaire ne suffisent pas à certifier que le tag v0.70.0 est publié.

## Pré-requis
- Xcode Command Line Tools
- Rust stable (`rustup`)
- `wasm-tools`
- `solidcraft-cli` fourni avec / correspondant à la version installée de SolidCraft

## Vérifier les outils
```bash
rustc --version
cargo --version
wasm-tools --version
solidcraft-cli --version
```

## Compiler et valider
```bash
cd WoodNestPro_v0_2
SOLIDCRAFT_REF=v0.70.0 ./scripts/build.sh
```
Si le tag `v0.70.0` ne peut pas être téléchargé, ne remplacez pas le WIT par un fichier d'une autre version. Il faut obtenir le fichier `crates/craft-plugin/wit/plugin.wit` du commit exact utilisé pour construire votre application et le placer dans `wit/plugin.wit`, puis relancer :
```bash
./scripts/build.sh
```
Le script ne crée `dist/woodnest-pro.zip` qu'après le build, `solidcraft-cli plugin check` et `solidcraft-cli plugin test`.

## Installation
Dans SolidCraft : Preferences > Plugins > Install plugin… puis sélectionner `dist/woodnest-pro.zip`. Vérifier les informations et autoriser l'installation.
