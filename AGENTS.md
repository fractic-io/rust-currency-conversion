# fractic-currency-conversion

Currency conversion at the exchange rates of a date (openexchangerates.org
today, provider-agnostic by design): `FxUtil` over an `FxRepository` with a
file-cache datasource and an HTTP datasource, the `RateTable` entity,
`CurrencyConversionCtxView`.

- `src/hdr/mod.rs` is the public interface: it lists every name a client can
  import, and `lib.rs` re-exports it at the crate root. Code can move behind
  it freely; a name added, renamed or removed there changes the interface.
- `README.md` is also the crate's rustdoc front page, and its examples run
  as doctests.
- A new provider is a new
  `src/impl/data/datasources/<provider>_datasource.rs` (trait + Impl) with
  its `src/impl/data/models/<provider>_model.rs`, wired in
  `fx_repository_impl.rs`; the domain and `util.rs` stay unchanged. Only
  domain types leave the crate.
