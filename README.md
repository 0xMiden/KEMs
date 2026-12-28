# [RustCrypto]: Key Encapsulation Mechanisms (KEMs)

[![Project Chat][chat-image]][chat-link]
[![Dependency Status][deps-image]][deps-link]

Collection of [Key Encapsulation Mechanisms] (KEMs) written in pure Rust.

> [!NOTE]
> This is Miden's fork of [RustCrypto/KEMs]. The default branch is `miden`,
> a linear series of Miden's commits rebased on top of `master`, which mirrors
> `RustCrypto/KEMs:master`. See [MIDEN.md](./MIDEN.md) for the branch model,
> release tags and maintenance rules.

# About

KEMs are public-key algorithms designed to secure symmetric key material for transmission, and are 
commonly used in transport encryption protocols (e.g. [TLS]) and hybrid cryptosystems (e.g. [HPKE]).

## Crates

Miden maintains the crates it consumes from this fork, published under
`miden-` prefixed names so they do not collide with the upstream crates on
crates.io. Their directories keep the upstream names to keep rebases of
`miden` onto `master` conflict-free (see [MIDEN.md](./MIDEN.md)):

| Name                     | Directory          | crates.io                                                                            | Docs                                                                                  | Description                                     |
|--------------------------|--------------------|--------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------|-------------------------------------------------|
| [`miden‑ml-kem`](./ml-kem) | `ml-kem/`        | [![crates.io](https://img.shields.io/crates/v/miden-ml-kem.svg?logo=rust)](https://crates.io/crates/miden-ml-kem) | [![Documentation](https://docs.rs/miden-ml-kem/badge.svg)](https://docs.rs/miden-ml-kem) | ML-KEM (FIPS 203) with custom hash suites       |
| [`miden‑module-lattice`](./module-lattice) | `module-lattice/` | [![crates.io](https://img.shields.io/crates/v/miden-module-lattice.svg?logo=rust)](https://crates.io/crates/miden-module-lattice) | [![Documentation](https://docs.rs/miden-module-lattice/badge.svg)](https://docs.rs/miden-module-lattice) | Arithmetic used by `miden-ml-kem`               |

The remaining upstream crates (`dhkem`, `frodo-kem`, `hqc-kem`, `sntrup-kem`,
`x-wing`) are carried along for upstream parity; Miden does not maintain or
publish them.

## License

All crates licensed under either of

- [Apache License, Version 2.0](http://www.apache.org/licenses/LICENSE-2.0)
- [MIT license](http://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

[//]: # "badges"
[chat-image]: https://img.shields.io/badge/zulip-join_chat-blue.svg
[chat-link]: https://rustcrypto.zulipchat.com/#narrow/stream/406484-KEMs
[deps-image]: https://deps.rs/repo/github/0xMiden/KEMs/status.svg
[deps-link]: https://deps.rs/repo/github/0xMiden/KEMs

[//]: # "links"
[RustCrypto]: https://github.com/RustCrypto/
[RustCrypto/KEMs]: https://github.com/RustCrypto/KEMs
[Key Encapsulation Mechanisms]: https://en.wikipedia.org/wiki/Key_encapsulation_mechanism
[TLS]: https://en.wikipedia.org/wiki/Transport_Layer_Security
[HPKE]: https://datatracker.ietf.org/doc/rfc9180/
