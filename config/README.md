# `ezb-node-config`

This library aims to simplify `ezb-node`-based applications, by making their Zigbee configuration declarative, in a TOML file.

## Two faces

The crate has two faces:

- gen. the one used in an application's *build dependencies*. This is the only one an application explicitly lists in its `Cargo.toml`. It converts TOML to a `.conf.rs` module.
- non-gen, which is brought in via `ezb-node` indirectly. In Image 1, the rightmost arrow depicts this use.

![](.images/config.svg)

*Image 1. Relations in a build*

<!-- source: 
https://www.tldraw.com/f/Yj54CyNjX1K0-GNhxatFM?d=v-101.-28.1450.965.page
-->

In non-gen use, the *node type is fixed* (to `coordinator` or `router`), whereas gen allows any node types to be declared in the TOML.

This arrangement combines *type safety* of Rust with the apparent ease of writing a TOML. It's also balancing with the use of feature flags. All this is kind of complex, but the complexity is away from the end application.


### Building (`feature "gen"`)

- Happens within the *host* target.
- All node types are enabled (available) at once (`coordinator, router`).

	>This is actually needed since a `build.rs` runs only on a crate level - not on individual `bin` targets. In `../apps/demos` we have multiple `bin`s with different node types.

<!-- #note_to_self
>Note: If being separate crates (currently they are not), `config-gen` would *still* need to depend on `config`. This is because in `quote!` macros it makes sense to have access to the structs used within there. The IDE *actually understands* what's going on within those quotes!
-->

### Runtime

Your application code gets the configuration as a read-only struct. It only deals with `ezb-node`, configuration comes indirectly.


## Build

<!-- #ai: Let's make the examples using Justfile. This section is intended for developers of the library.
-->

The crate is built in each of its configurations: as a generator (for `build.rs`), and for a coordinator or a router application.

```
$ just build-all
```

## Tests

```
$ just test
```
