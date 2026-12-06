# Day 06 — Obscured Airfield

## Approche (partie 1)

La grille est un carré `n × n` ; chaque ligne d'entrée liste des fils entre lumières. On modélise ça comme un **graphe non orienté** : `HashMap<u32, Vec<u32>>` (ID → voisins).

Idée pour trouver le centre : c'est la lumière **la plus proche de toutes les autres** (excentricité minimale, c'est-à-dire la plus petite « distance maximale » vers un autre nœud). Les distances s'obtiennent par un **BFS** (parcours en largeur) depuis chaque nœud. Dans une grille carrée de côté impair, ce nœud est unique.

## Rust concepts

### `HashMap<K, Vec<V>>` et l'API `entry`
Pour ajouter un voisin sans se demander si la clé existe :
```rust
graph.entry(a).or_default().push(b);
```
`entry` renvoie l'emplacement (vide ou occupé), `or_default()` insère un `Vec` vide si besoin et renvoie un `&mut Vec`.

### Arête non orientée
`1-2` signifie aussi `2-1` : il faut deux `push` (a→b et b→a), sinon le BFS ne remonte pas les fils.

### Parsing
- `line.split_once('-')` → `Option<(&str, &str)>`
- `rest.split(',')` + `.map(|s| s.parse::<u32>().unwrap())`

### `unwrap`
Extrait la valeur d'un `Option` (`Some`) ou d'un `Result` (`Ok`), et **panique** sinon. Acceptable sur une entrée de puzzle bien formée ; `expect("msg")` donne un meilleur message d'erreur ; `?` propage l'erreur à l'appelant.

### BFS
File `VecDeque<u32>` + `HashMap<u32, u32>` des distances (la présence dans la map sert aussi de « déjà visité »).

```rust
while let Some(current) = queue.pop_front() {
    let d = dist[&current];
    for &n in &graph[&current] {
        if !dist.contains_key(&n) {
            dist.insert(n, d + 1);
            queue.push_back(n);
        }
    }
}
```
- `while let Some(current) = queue.pop_front()` : `pop_front` renvoie un `Option<u32>` ; le motif `Some(current)` crée une **nouvelle variable à chaque tour** ; la boucle s'arrête sur `None` (file vide).
- `dist[&current]` : l'indexation d'une `HashMap` prend une référence ; `d` est une **copie** (`u32` est `Copy`), donc on peut ensuite modifier `dist` sans conflit d'emprunt.
- `for &n in &graph[&current]` : on itère sur un `&Vec<u32>` (emprunt, pas de déplacement) ; les éléments sont des `&u32` et le motif `&n` les déréférence en `u32`.

Animation pas à pas des variables : [day06_bfs.html](day06_bfs.html) (à ouvrir dans un navigateur).

### Partie 1 : `min_by_key`
```rust
graph.keys().copied()
    .min_by_key(|&id| distances(&graph, id).values().copied().max().unwrap())
    .unwrap()
```
- `keys()` itère sur des `&u32` ; `.copied()` les transforme en `u32`.
- `min_by_key(|&id| ...)` renvoie l'élément dont la **clé** est la plus petite (ici : la distance maximale, c'est-à-dire l'excentricité), pas la clé elle-même. Renvoie un `Option`, d'où le `unwrap`.
- `|&id| ...` est une **closure** ; `&id` déstructure la référence reçue.
- Le centre est unique si le côté de la grille est impair ; sinon `min_by_key` renverrait un des ex æquo, sans prévenir.

Exemple : le centre `6` a une excentricité de 2, les milieux d'arête 3, les coins 4.

## Partie 2 : orienter la grille

### Idée
1. **Coordonnées locales** (`local_coords`) : dans une grille, la distance depuis un coin `A = (0,0)` vaut `r + c`, et depuis le coin voisin `B = (0, n-1)` vaut `r + (n-1-c)`. Deux BFS donnent donc `r = (dA + dB - (n-1)) / 2` et `c = (dA - dB + (n-1)) / 2`.
2. **Orientation** (`part2`) : un carré a 8 symétries (échange éventuel des axes × signe de chaque axe). Pour chacune, on calcule le décalage qui place la lumière 1 sur sa cible, et on garde celle où les lumières 2 et 3 tombent aussi sur leur cible. On l'applique ensuite à la lumière demandée.

### Rust
- **Coins** : `graph.keys().copied().filter(|id| graph[id].len() == 2).collect::<Vec<_>>()`. `filter` donne une `&u32`, d'où `graph[id]` sans `&`.
- **`isqrt()`** : racine carrée entière (`graph.len().isqrt()`), pas besoin de passer par des flottants.
- **`as i32`** : conversion numérique explicite ; nécessaire car les différences peuvent être négatives.
- **`collect()` vers une `HashMap`** : un itérateur de paires `(clé, valeur)` se collecte en `HashMap` selon le type de retour.
- **Closure qui destructure** : `|(r, c): Pos| ...` ; une closure peut capturer son environnement (`swap`, `sx`, `sy`, `coords`, `shift`) par référence.
- **`return` dans une boucle imbriquée** : sort directement de la fonction dès qu'on a trouvé la bonne orientation ; le `panic!` final ne s'exécute que si l'entrée est incohérente.
- **`iter().all(|&(id, want)| ...)`** : vrai si le prédicat est vrai pour tous les éléments ; `&(id, want)` déstructure la référence au tuple.
