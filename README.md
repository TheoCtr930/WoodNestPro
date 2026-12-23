# WoodNest Pro 0.2.0 — projet source Rust

Plugin SolidCraft de calepinage guillotine pour menuiserie générale.
Configuration par défaut : panneau 2440 × 1220 mm, marge 10 mm, trait de scie 3,2 mm.

## État
Ce dépôt contient le moteur Rust et la définition du package. Le composant `.wasm` n'est pas inclus tant que le WIT exact de la version de SolidCraft cible n'a pas été récupéré et que la compilation/check/test ne sont pas exécutés avec `solidcraft-cli`.

## Entrée
`optimiser_debit` reçoit `pieces_csv` (colonnes `ref,length,width,qty,grain`) et les paramètres du panneau. Il renvoie le nombre de panneaux, les coordonnées des pièces, les rotations, les rectangles de chutes et le rendement matière.

## Compilation
Sur macOS :
```bash
rustup toolchain install stable
rustup target add wasm32-unknown-unknown
cargo install wasm-tools
# Copier le WIT officiel de la version SolidCraft ciblée dans wit/plugin.wit
./scripts/build.sh
```
Puis :
```bash
solidcraft-cli plugin check dist/woodnest-pro
solidcraft-cli plugin test dist/woodnest-pro --require-cases
```
Le ZIP final est créé dans `dist/woodnest-pro.zip` seulement si la compilation et les validations réussissent.

## Limites fonctionnelles v0.2
Moteur guillotine heuristique (pas optimum global garanti), pièces rectangulaires uniquement. Les plans sont des coordonnées de débit; la version actuelle ne génère pas encore de trajectoire machine CNC. Vérifier les séquences de coupe avec l'opérateur et le modèle de scie.
