use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Terminal {
    #[env(
        "DEFAULT_WALLET",
        default = "0xD05A1A9E7a0Db557e45803E76449D02e9DAF51c1"
    )]
    pub default_wallet: String,
    #[env(
        "POLYMARKET_GAMMA_URL",
        default = "https://gamma-api.polymarket.com"
    )]
    pub polymarket_gamma_url: String,
    #[env(
        "POLYMARKET_DATA_URL",
        default = "https://data-api.polymarket.com"
    )]
    pub polymarket_data_url: String,
    #[env("POLYMARKET_CLOB_URL", default = "https://clob.polymarket.com")]
    pub polymarket_clob_url: String,
    #[env("HYPERLIQUID_URL", default = "https://api.hyperliquid.xyz")]
    pub hyperliquid_url: String,
}
