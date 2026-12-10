// Crate-internal.
// ---

pub(crate) mod data {
    pub(crate) mod datasources {
        pub(crate) mod cache_datasource;
        pub(crate) mod open_exchange_rates_datasource;
    }
    pub(crate) mod models {
        pub(crate) mod open_exchange_rates_model;
    }
    pub(crate) mod repositories {
        pub(crate) mod fx_repository_impl;
    }
}

pub(crate) mod domain {
    pub(crate) mod entities {
        pub(crate) mod rate_table;
    }
    pub(crate) mod repositories {
        pub(crate) mod fx_repository;
    }
}

// Short paths for the rest of the crate.
// ---

pub(crate) mod exports {
    pub(crate) mod entities {
        pub(crate) use crate::domain::entities::rate_table::*;
    }
}
