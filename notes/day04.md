# Day 04 — Perilous Pier

## Rust concepts

### `&str` vs `&[u8]`
`s[i]` n'existe pas sur `str` (UTF-8 : un caractère peut faire plusieurs octets). `as_bytes()` donne un `&[u8]` indexable en O(1). Valable ici car l'entrée est de l'ASCII.

### Littéraux d'octets
`b'?'` est un `u8`, pas un `char`. On compare donc des `u8` entre eux (`c == b'?'`).

### `enumerate()` et motif `&c`
`bytes.iter().enumerate()` produit `(usize, &u8)`. Écrire `for (i, &c)` déréférence directement : `c` est un `u8`.

### `Option<u8>` et `vec![None; p]`
`None` = « rien d'imposé », `Some(c)` = « couleur imposée ». `vec![valeur; n]` clone la valeur `n` fois (il faut `Clone`, ce qu'`Option<u8>` est).

### `match` : motifs, garde, ordre, exhaustivité
```rust
match pattern[i % p] {
    None => pattern[i % p] = Some(c),
    Some(x) if x != c => continue 'periods,
    Some(_) => {}
}
```
- Un motif **destructure** : `Some(x)` ouvre l'`Option` et nomme son contenu `x`.
- La **garde** (`if ...`) ajoute une condition au bras.
- Les bras sont testés **dans l'ordre** ; le premier qui correspond gagne. On atteint `Some(_)` seulement si `x == c`.
- `_` = « je m'en fiche de la valeur ».
- `match` doit être **exhaustif** : tous les cas doivent être couverts.
- Tous les bras ont le même type : `()` pour l'affectation et `{}`, `!` pour `continue` (le type « ne revient jamais », compatible avec tout).
- `pattern[i % p]` est lu par copie car `Option<u8>` est `Copy` ; sinon l'affectation dans le bras `None` poserait problème au borrow checker.

### Labels de boucle
`'periods: for ...` puis `continue 'periods` abandonne la boucle interne et passe à l'itération suivante de la boucle **externe**. Sans label, `continue` ne concerne que la boucle la plus proche.

### `return` dans une boucle, `unreachable!`
Le compilateur exige une valeur après la boucle. `unreachable!("...")` documente que ce point est logiquement impossible (ici `p == len` marche toujours) et panique si l'hypothèse est fausse.

### `lines()` + `collect::<String>()` (partie 2)
`input.lines().collect()` recolle les lignes en un `String`. L'annotation `let barcode: String` dit à `collect` quel type produire (il sait construire plein de collections).

### `.sum()` (partie 1)
`input.lines().map(min_instructions).sum()` : le type de retour `usize` de la fonction guide l'inférence de `sum`. On peut passer une fonction directement à `map`.

## Algo (rappel court)
Pour une période `p`, les positions `i ≡ r (mod p)` doivent toutes porter la même couleur (les `?` ne comptent pas). On teste `p = 1, 2, ...` et on garde le premier qui marche.

## Pistes d'optimisation (optionnel)
Complexité O(n²) dans le pire cas. Suffisant ici ; on pourrait mapper les 6 couleurs sur un `[Option<u8>; 6]`, ou sortir plus tôt.
