//! The crate's public interface. Every name a client imports is listed here
//! and reached at the crate root.

// The util.
pub use crate::util::{FxUtil, IntoCurrency};

// The context view, with the items `define_ctx_view!` generates next to it.
pub use crate::context::*;

// Entities.
pub use crate::domain::entities::rate_table::RateTable;

// Errors.
pub use crate::errors::{
    CacheIoError, CacheSerializationError, InvalidIsoCurrency, OpenExchangeRatesApiError,
    RateMissingForCurrency,
};
