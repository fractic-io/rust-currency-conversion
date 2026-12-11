# fractic-currency-conversion

Converts amounts between currencies at the exchange rates of a given date.
`FxUtil` gets the rates from the Open Exchange Rates API
(openexchangerates.org) and caches them on disk.

## Use

```rust,no_run
use chrono::NaiveDate;
use fractic_currency_conversion::FxUtil;

# async fn example() -> Result<(), fractic_server_error::ServerError> {
let fx = FxUtil::using_open_exchange_rates_api("my-app-id", "fx-cache")?;

let date = NaiveDate::from_ymd_opt(2024, 3, 1).unwrap();
let euros = fx.convert(date, "USD", "EUR", 100.0).await?;
# Ok(())
# }
```

The arguments of `using_open_exchange_rates_api` are the app id of an Open
Exchange Rates account and the cache directory. A currency is an ISO 4217
code as a string, or an `iso_currency::Currency`.

The rates of a date are fetched on the first conversion for that date and
written to the cache directory as a JSON file named after the date. A date
that is in the cache is never fetched again.

### Context

`FxUtil::using_open_exchange_rates_api_from_secrets` takes the app id from
the application's context instead, as a `&impl CurrencyConversionCtxView`.
The view needs one secret, `OPEN_EXCHANGE_RATES_APP_ID`. A context declared
with `define_ctx!` from `fractic-context` declares the secret and lists the
view:

```rust,no_run
use fractic_context::define_ctx;
use fractic_currency_conversion::FxUtil;

define_ctx!(
    name: Ctx,
    env {},
    secrets_fetch_region: SECRETS_REGION,
    secrets_fetch_id: SECRETS_ID,
    secrets {
        OPEN_EXCHANGE_RATES_APP_ID: String,
    },
    deps {},
    views {
        fractic_currency_conversion::CurrencyConversionCtxView,
    }
);

# async fn example() -> Result<(), fractic_server_error::ServerError> {
let ctx = Ctx::init().await?;
let fx = FxUtil::using_open_exchange_rates_api_from_secrets(&*ctx, "fx-cache")?;
# Ok(())
# }
```

`Ctx::init` reads the secret from the AWS Secrets Manager secret that the
environment variables `SECRETS_REGION` and `SECRETS_ID` name.

## Status

Beta. The interface is the crate root: every public name is imported as
`fractic_currency_conversion::<Name>`. It can still change between versions.
