# fractic-currency-conversion

Currency conversion at the exchange rates of a date (openexchangerates.org
today, provider-agnostic by design): `FxUtil` over an `FxRepository` with a
file-cache datasource and an HTTP datasource, the `RateTable` entity,
`CurrencyConversionCtxView`.

- `src/hdr/mod.rs` is the public interface: it names every export, and
  clients import them from the crate root. `README.md` is also the rustdoc
  front page, so `cargo test` compiles its examples.
- A new provider is a new
  `src/impl/data/datasources/<provider>_datasource.rs` (trait + Impl) with
  its `src/impl/data/models/<provider>_model.rs`, wired in
  `fx_repository_impl.rs`; the domain and `util.rs` stay unchanged. Only
  domain types leave the crate.
