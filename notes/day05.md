# Day 05 — Rhythmic Factory

## Rust concepts

### `enum` avec données
```rust
enum Button { Append(u64), Mul(u64), Div(u64), Replace(u8, u8), Oct, Bksp }
```
Chaque variante porte ses propres données (ou aucune). C'est le bon outil pour « une valeur qui est l'un de plusieurs cas ». `#[derive(Clone, Copy)]` permet de copier un `Button` librement (il est petit), `PartialEq`/`Debug` servent aux tests.

### `match` exhaustif sur un enum
`press` a un bras par variante, et le motif **destructure** : `Button::Replace(a, b)` nomme les deux données. Si on ajoute une variante sans bras, ça ne compile plus.

### `Option` pour dire « impossible »
`press` renvoie `Option<u64>` : `None` si dépassement de `u64` ou division par zéro.
- `checked_mul`, `checked_div` renvoient directement une `Option`.
- `.parse().ok()` transforme un `Result` en `Option` (on jette l'erreur).
- `?` dans une fonction qui renvoie `Option` : sort tout de suite avec `None` si la valeur est `None` (cf. `char::from_digit(...)?`).

### Inférence de type de `.parse()`
`format!("{value}{a}").parse().ok()` ne précise pas le type : Rust le déduit du type de retour `Option<u64>`.

### Formatage
`{value}` : variable nommée directement dans la chaîne. `{value:o}` : représentation octale. `"0"` + `"3"` donne `"03"` qui se parse en `3` : le cas « 0 remplacé » est gratuit.

### Astuces arithmétiques
`bksp` = `value / 10` (division entière : `7 / 10 == 0`).

### `parse_button` : `strip_prefix`, `split_once`
- `strip_prefix('[')` renvoie `Option<&str>` (le reste si le préfixe est là). On chaîne avec `.and_then(|s| s.strip_suffix(']'))`.
- `.expect("...")` = `unwrap` avec un message d'erreur.
- `split_once("->")` renvoie `Option<(&str, &str)>` : un `if let Some((a, b))` récupère les deux côtés.
- Un `match` sur `&str` accepte des littéraux (`"oct"`), le `_` couvre le reste.

### `part1` : BFS par couches avec `HashSet`
```rust
let mut reachable: HashSet<u64> = HashSet::from([0]);
for _ in 0..3 {
    let next: Vec<u64> = reachable.iter()
        .flat_map(|&v| buttons.iter().filter_map(move |&b| press(v, b)))
        .collect();
    reachable.extend(next);
}
reachable.iter().sum()
```
- **Emprunt** : on ne peut pas modifier `reachable` pendant qu'on l'itère (`iter()` l'emprunte). On construit donc `next` à part, puis `extend`.
- `flat_map` : pour chaque valeur, une sous-itération sur tous les boutons, aplatie en un seul flux.
- `filter_map` : applique la fonction et ne garde que les `Some`.
- `move` dans la closure interne : elle copie `v` (un `u64`) au lieu de l'emprunter, sinon `v` ne vivrait pas assez longtemps.
- Un `HashSet` dédoublonne : « chaque nombre compté une seule fois ». On garde les anciennes valeurs, car c'est « *au plus* trois pressions ».

## Partie 2 : exploration jusqu'au point fixe

```rust
let mut seen: HashSet<u64> = HashSet::from([0]);
let mut frontier = vec![0];
while !frontier.is_empty() {
    let mut next = Vec::new();
    for &v in &frontier {
        for &b in &buttons {
            if let Some(n) = press(v, b).filter(|&n| n < 10_000) {
                if seen.insert(n) { next.push(n); }
            }
        }
    }
    frontier = next;
}
```
- **Pourquoi ça termine** : l'écran est limité à 4 chiffres, donc il n'y a que 10 000 valeurs possibles. Chaque valeur n'entre dans la « frontière » qu'une fois, donc la boucle s'arrête quand plus rien de nouveau n'apparaît.
- **Frontière** : on ne rejoue les boutons que sur les valeurs *découvertes au dernier tour* (inutile de refaire les anciennes). C'est un vrai BFS.
- **`HashSet::insert`** renvoie un `bool` : `true` si la valeur est nouvelle. Une seule opération fait « tester + ajouter ».
- **`Option::filter`** : `press(v, b).filter(|&n| n < 10_000)` transforme `Some(n)` en `None` si le prédicat est faux. Un bouton qui dépasse 4 chiffres « ne fait rien » : on ignore le résultat, et la valeur de départ est déjà dans `seen`.
- `while !frontier.is_empty()` : boucle tant qu'une condition est vraie (pas de nombre d'itérations connu à l'avance, contrairement à `for _ in 0..3`).
- `for &v in &frontier` emprunte le `Vec` sans le consommer ; on le remplace ensuite par `next` (l'ancien est libéré).

## Résultat
- Exemple : partie 1 = 4268, partie 2 = 35332647 (tests ok).
- Entrée réelle : partie 1 = 19034, partie 2 = 41401153.
