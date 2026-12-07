# Day 07 — Pelle de secours et baril quantique

## Approche

Chaque ligne décrit un lien entre des positions 2D :

| Ligne | Équation (par axe) |
|-------|--------------------|
| `X is at 123,456` | `X = c` |
| `Y is -2,+8 from X` | `Y - X = d` |
| `Z is between X and Y` | `2Z - X - Y = 0` |

**Partie 1** (SHOVEL) : on pourrait résoudre par récursion (`SHOVEL` → `C` → `D` → …), et c'était ma première version.

**Partie 2** (X) : la récursion ne suffit plus. Deux pièges :

1. **Un même nom peut apparaître sur plusieurs lignes** (chaque ligne est un fait différent). Un `HashMap<String, Rule>` écrase silencieusement les anciennes lignes → il faut un `Vec<(String, Rule)>`.
2. **Certaines positions n'ont aucune définition directe** (`MJDH` n'apparaît que comme source). Elles ne sont déterminées qu'*en combinaison* : par exemple deux décalages `(-54,-35)` et `(+54,+35)` s'annulent, ce qui donne `DKV = PRR + (54,35)`. Aucune propagation pas à pas ne voit ça.

Solution générale : un **système d'équations linéaires**, résolu par **élimination de Gauss-Jordan**. Les coordonnées x et y partagent les mêmes coefficients, donc chaque ligne de la matrice porte deux seconds membres. Une position est connue seulement si sa ligne réduite ne mentionne *aucune autre* inconnue ; sinon on panique avec « not uniquely determined » plutôt que de deviner.

## Rust concepts

### `enum` avec données + *slice patterns*
```rust
match words.as_slice() {
    [name, "is", "at", xy] => ...,
    [name, "is", delta, "from", other] => ...,
    [name, "is", "between", a, "and", b] => ...,
    _ => panic!(...),
}
```
`as_slice()` transforme `Vec<&str>` en `&[&str]`. Un identifiant *lie* l'élément, un littéral doit être égal. La forme (longueur + mots-clés) choisit la branche. Le `_` est obligatoire : `match` doit être exhaustif.

### Les arms renvoient un tuple
Chaque branche renvoie `(name, rule)` ; un seul `push` après le `match` évite de répéter l'insertion.

### `parse::<i64>()` accepte `+`
`"+17".parse::<i64>()` fonctionne, pas de traitement spécial. Le type est inféré depuis le type de retour de `parse_pair`.

### `split_once`
`"-2,+8".split_once(',')` → `Option<(&str, &str)>`.

### `to_string()` : possédé vs emprunté
`Rule` possède ses `String` pour pouvoir vivre plus longtemps que le texte d'entrée ; les `&str` ne sont que des emprunts de `input`.

### `?` sur un `Option` (première version)
```rust
match rules.get(name)? { ... }
```
Nom inconnu → `None` renvoyé immédiatement. Chaque `?` remonte l'échec.

### Itérer sur `&Vec<(String, Rule)>`
`for (name, rule) in &rules` : le motif `(name, rule)` destructure `&(String, Rule)` ; grâce aux *default binding modes*, `name` et `rule` deviennent des références.

### `entry().or_insert` pour numéroter les inconnues
```rust
let next = columns.len();
*columns.entry(name).or_insert(next)
```
Donne le numéro de colonne existant, ou en alloue un nouveau. On calcule `next` *avant* `entry` à cause de l'emprunt mutable de la map.

### Lifetimes : `fn column<'a>(columns: &mut HashMap<&'a str, usize>, name: &'a str)`
La map stocke des `&str` qui viennent de `rules` ; `'a` dit au compilateur que ces emprunts vivent aussi longtemps que `name`.

### Itérateurs utiles
- `max_by(|&a, &b| ...total_cmp(...))` : `f64` n'est pas `Ord` (à cause de `NaN`), donc pas de `max_by_key` ; `total_cmp` donne un ordre total.
- `iter_mut().zip(&pivot).for_each(...)` : opération ligne par ligne.
- `rows.swap(i, j)`, `.find(...)`, `.all(...)`.

### Pourquoi `pivot = rows[pivot_row].clone()`
On ne peut pas emprunter `rows[pivot_row]` en lecture pendant qu'on itère `rows.iter_mut()` : le *borrow checker* refuse. On clone la ligne pivot (une seule ligne, coût négligeable).

### Gauss-Jordan en bref
Pour chaque colonne : choisir le plus grand coefficient (*pivot partiel*, limite les erreurs d'arrondi), normaliser la ligne, soustraire un multiple de cette ligne à **toutes** les autres. Colonne sans pivot = variable libre (non déterminée). Les `f64` suffisent ici (petits coefficients, résultats entiers) → `round() as i64` à la fin.

## Limites connues
- `f64` + arrondi : correct pour cet input, pas une garantie générale (des rationnels exacts seraient plus sûrs).
- Matrice dense `~784 × 786` : ~4 ms, largement suffisant.
- Un système incohérent (équations contradictoires) n'est pas détecté.

## Clippy
Rien à signaler.
