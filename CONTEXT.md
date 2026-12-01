# Codice Fiscale Studio · Rust

A Laravel for Rust showcase application demonstrating every feature of the `codicefiscale` and `laravel-codicefiscale` crates, the Rust port of `robertogallea/laravel-codicefiscale`. It is the twin of the PHP showcase `robertogallea/laravel-codicefiscale-showcase`: same pages, same story. The crates' own `CONTEXT.md` is the canonical glossary for codice fiscale domain concepts (`CodiceFiscale`, `BirthPlace`, `Omocodia`, `Canonical form`, `Attributable birthplace code`, and so on) and is not duplicated here — the terms below exist only to disambiguate names that collide between the crates and this showcase's own code.

## Language

**Person (value object)**:
The core crate's immutable `codicefiscale::Person` — the input to the generator and the comparison target for matching. Never persisted, never has an id.
_Avoid_: "Person" alone when the model is also in scope — always disambiguate.

**Person (record)**:
This showcase's own persisted person, backing the People directory demo. Stores its codice fiscale in a `CodiceFiscaleColumn`.
_Avoid_: "Person" alone, "PersonModel"

**Real repository**:
The adapter's `BirthPlaces`: the real ANPR/ISTAT/MAECI birthplace dataset, held in memory and replaced when `codice-fiscale:update-places` writes a new one. This is what the hero Calculate/Decode tool always uses.
_Avoid_: "default repository" alone, "database" (the dataset is a file, not a table)

**Demo repository**:
A fictional, hand-authored `BirthPlaceRepository` implementation (Atlantis, Narnia, Wakanda, ...) that exists solely to prove the repository contract is swappable, on the standalone Repository-swap Explore page. Never used by the hero tool.
_Avoid_: "custom repository" alone — always name which one when both are in play.
