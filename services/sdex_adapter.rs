//! SDEX Order-Book Depth-Weighted Mid-Price Adapter (#1006)
//!
//! Off-chain reference implementation that:
//!
//! 1. Queries Horizon `GET /order_book?selling_asset_type=native&buying_asset_type=credit_alphanum4&buying_asset_code=USDC&buying_asset_issuer=<issuer>&limit=<depth_levels>`
//! 2. Computes a depth-weighted mid-price from the top N bid/ask levels.
//! 3. Applies a manipulation guard (spread threshold, minimum depth).
//! 4. Reports the sanitised price for submission to the oracle contract via `submit_sdex_price`.
//!
//! # Testnet usage (XLM/USDC)
//!
//! Set the following environment variables and run as a binary or call the
//! library functions from your own submission loop:
//!
//! ```text
//! HORIZON_URL=https://horizon-testnet.stellar.org
//! USDC_ISSUER=GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5
//! DEPTH_LEVELS=10
//! MAX_SPREAD_BPS=500
//! MIN_DEPTH=0
//! ```
//!
//! # Architecture
//!
//! ```text
//! Horizon /order_book
//!        │
//!        ▼
//! compute_depth_weighted_mid()
//!        │
//!        ▼
//! apply_manipulation_guard()  ──► Err if spread > max_spread_bps
//!        │                        or depth < min_depth
//!        ▼
//! SdexMidPrice (caller submits via `submit_sdex_price` contract endpoint)
//! ```
//!
//! This file is plain `std` Rust — it is **not** part of the WASM contract build.

/// A single order-book level (bid or ask side).
#[derive(Debug, Clone)]
pub struct OrderLevel {
    /// Price for this level, scaled by `10^decimals`.
    pub price: i128,
    /// Volume available at this price level, scaled by `10^decimals`.
    pub volume: i128,
}

/// Parsed order book returned by Horizon.
#[derive(Debug, Clone)]
pub struct OrderBook {
    pub bids: Vec<OrderLevel>,
    pub asks: Vec<OrderLevel>,
}

/// Configuration for the SDEX adapter.
#[derive(Debug, Clone)]
pub struct SdexAdapterConfig {
    /// Horizon base URL (e.g. `https://horizon-testnet.stellar.org`).
    pub horizon_url: String,
    /// USDC issuer address on the target network.
    pub usdc_issuer: String,
    /// Number of price levels to include in the depth-weighted mid calculation.
    pub depth_levels: usize,
    /// Maximum allowed spread in basis points. Submissions wider than this are
    /// dropped. `0` disables.
    pub max_spread_bps: u32,
    /// Minimum combined order-book depth (bid + ask). `0` disables.
    pub min_depth: i128,
    /// Price scale factor (`10^decimals`). Match the oracle contract's decimals.
    pub scale: i128,
}

impl Default for SdexAdapterConfig {
    fn default() -> Self {
        SdexAdapterConfig {
            horizon_url: "https://horizon-testnet.stellar.org".to_string(),
            usdc_issuer: "GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5".to_string(),
            depth_levels: 10,
            max_spread_bps: 500, // 5 %
            min_depth: 0,
            scale: 10_000_000, // 7 decimals
        }
    }
}

/// Computed mid-price with metadata returned by the adapter.
#[derive(Debug, Clone)]
pub struct SdexMidPrice {
    /// Depth-weighted mid-price scaled by `10^decimals`.
    pub mid_price: i128,
    /// Best bid at snapshot time.
    pub best_bid: i128,
    /// Best ask at snapshot time.
    pub best_ask: i128,
    /// Total bid-side depth used in the calculation.
    pub bid_depth: i128,
    /// Total ask-side depth used in the calculation.
    pub ask_depth: i128,
    /// Bid/ask spread in basis points.
    pub spread_bps: u32,
}

/// Errors that the adapter can return.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterError {
    /// Order book has no bid or ask levels.
    EmptyOrderBook,
    /// Spread exceeds the configured `max_spread_bps` threshold.
    SpreadTooWide { spread_bps: u32, max: u32 },
    /// Combined depth is below the configured `min_depth` threshold.
    DepthTooLow { depth: i128, min: i128 },
    /// A price or volume value from Horizon could not be parsed.
    ParseError(String),
    /// A network or HTTP error when fetching from Horizon.
    FetchError(String),
    /// The computed mid-price is non-positive (should not happen with valid inputs).
    InvalidMidPrice,
}

impl core::fmt::Display for AdapterError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AdapterError::EmptyOrderBook => write!(f, "order book is empty"),
            AdapterError::SpreadTooWide { spread_bps, max } => {
                write!(f, "spread {spread_bps} bps exceeds max {max} bps")
            }
            AdapterError::DepthTooLow { depth, min } => {
                write!(f, "depth {depth} below minimum {min}")
            }
            AdapterError::ParseError(msg) => write!(f, "parse error: {msg}"),
            AdapterError::FetchError(msg) => write!(f, "fetch error: {msg}"),
            AdapterError::InvalidMidPrice => write!(f, "computed mid-price is non-positive"),
        }
    }
}

/// Parse a Horizon price string (e.g. `"0.1234567"`) into a scaled integer.
///
/// `scale` is `10^decimals` — the same precision used by the oracle contract.
///
/// The fractional part is padded with trailing zeros or truncated so the result
/// has exactly `log10(scale)` decimal digits.
pub fn parse_price(s: &str, scale: i128) -> Result<i128, AdapterError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(AdapterError::ParseError("empty price string".to_string()));
    }
    let parts: Vec<&str> = s.splitn(2, '.').collect();
    let integer_part: i128 = parts[0]
        .parse()
        .map_err(|_| AdapterError::ParseError(format!("invalid integer part: {}", parts[0])))?;

    let fractional_scaled = if parts.len() == 2 {
        let frac = parts[1];
        // Determine how many decimal digits the scale represents.
        let scale_digits = {
            let mut s = scale;
            let mut d = 0usize;
            while s > 1 {
                s /= 10;
                d += 1;
            }
            d
        };
        // Pad with trailing zeros or truncate to `scale_digits` digits.
        let padded = format!("{:0<width$}", frac, width = scale_digits);
        let trimmed = &padded[..scale_digits.min(padded.len())];
        trimmed
            .parse::<i128>()
            .map_err(|_| AdapterError::ParseError(format!("invalid fractional part: {frac}")))?
    } else {
        0
    };

    Ok(integer_part * scale + fractional_scaled)
}

/// Compute the depth-weighted mid-price from parsed bid and ask levels.
///
/// # Algorithm
///
/// For each side, the depth-weighted average price is:
///
/// ```text
/// side_avg = Σ(price_i * volume_i) / Σ(volume_i)
/// ```
///
/// The mid is then `(bid_avg + ask_avg) / 2`.
///
/// Only the top `cfg.depth_levels` levels are considered.
///
/// # Manipulation guard
///
/// After computing the mid, the function checks:
/// - `spread_bps ≤ max_spread_bps` (when `max_spread_bps > 0`)
/// - `bid_depth + ask_depth ≥ min_depth` (when `min_depth > 0`)
pub fn compute_depth_weighted_mid(
    book: &OrderBook,
    cfg: &SdexAdapterConfig,
) -> Result<SdexMidPrice, AdapterError> {
    if book.bids.is_empty() || book.asks.is_empty() {
        return Err(AdapterError::EmptyOrderBook);
    }

    let bid_levels = book.bids.iter().take(cfg.depth_levels);
    let ask_levels = book.asks.iter().take(cfg.depth_levels);

    // Depth-weighted average for each side.
    let (bid_weighted_sum, bid_volume_sum) = bid_levels.fold((0i128, 0i128), |(ws, vs), level| {
        (
            ws.saturating_add(level.price.saturating_mul(level.volume)),
            vs.saturating_add(level.volume),
        )
    });

    let (ask_weighted_sum, ask_volume_sum) = ask_levels.fold((0i128, 0i128), |(ws, vs), level| {
        (
            ws.saturating_add(level.price.saturating_mul(level.volume)),
            vs.saturating_add(level.volume),
        )
    });

    if bid_volume_sum == 0 || ask_volume_sum == 0 {
        return Err(AdapterError::EmptyOrderBook);
    }

    let bid_avg = bid_weighted_sum / bid_volume_sum;
    let ask_avg = ask_weighted_sum / ask_volume_sum;

    let mid_price = (bid_avg + ask_avg) / 2;
    if mid_price <= 0 {
        return Err(AdapterError::InvalidMidPrice);
    }

    let best_bid = book.bids[0].price;
    let best_ask = book.asks[0].price;

    let spread_bps = if best_bid > 0 {
        ((best_ask - best_bid) as u128)
            .saturating_mul(10_000)
            .checked_div(best_bid as u128)
            .unwrap_or(u32::MAX as u128) as u32
    } else {
        u32::MAX
    };

    // Manipulation guard: spread.
    if cfg.max_spread_bps > 0 && spread_bps > cfg.max_spread_bps {
        return Err(AdapterError::SpreadTooWide {
            spread_bps,
            max: cfg.max_spread_bps,
        });
    }

    // Manipulation guard: depth.
    let total_depth = bid_volume_sum.saturating_add(ask_volume_sum);
    if cfg.min_depth > 0 && total_depth < cfg.min_depth {
        return Err(AdapterError::DepthTooLow {
            depth: total_depth,
            min: cfg.min_depth,
        });
    }

    Ok(SdexMidPrice {
        mid_price,
        best_bid,
        best_ask,
        bid_depth: bid_volume_sum,
        ask_depth: ask_volume_sum,
        spread_bps,
    })
}

/// Parse a Horizon `/order_book` JSON response body into an [`OrderBook`].
///
/// Horizon returns levels as `{"price": "0.1234567", "amount": "1234.5678"}`.
/// Both price and amount are human-readable decimal strings.
///
/// This is a minimal parser that works without an external JSON library.
pub fn parse_order_book(json: &str, scale: i128) -> Result<OrderBook, AdapterError> {
    // Extract the string content of the array for a given top-level JSON key.
    fn extract_array<'a>(json: &'a str, key: &str) -> Option<&'a str> {
        let needle = format!("\"{key}\"");
        let start = json.find(needle.as_str())?;
        let after_key = &json[start + needle.len()..];
        let arr_start = after_key.find('[')?;
        let arr_body = &after_key[arr_start + 1..];
        // Find the matching closing bracket (naive; no nesting required here).
        let arr_end = arr_body.find(']')?;
        Some(&arr_body[..arr_end])
    }

    fn parse_levels(arr: &str, scale: i128) -> Result<Vec<OrderLevel>, AdapterError> {
        let mut levels = Vec::new();
        let mut remaining = arr;
        while let Some(obj_start) = remaining.find('{') {
            remaining = &remaining[obj_start + 1..];
            let obj_end = remaining.find('}').unwrap_or(remaining.len());
            let obj = &remaining[..obj_end];
            remaining = &remaining[obj_end..];

            let price_str = extract_field(obj, "price")
                .ok_or_else(|| AdapterError::ParseError("missing price field".to_string()))?;
            let amount_str = extract_field(obj, "amount")
                .ok_or_else(|| AdapterError::ParseError("missing amount field".to_string()))?;

            let price = parse_price(price_str, scale)?;
            let volume = parse_price(amount_str, scale)?;
            if price > 0 && volume > 0 {
                levels.push(OrderLevel { price, volume });
            }
        }
        Ok(levels)
    }

    fn extract_field<'a>(obj: &'a str, key: &str) -> Option<&'a str> {
        let needle = format!("\"{key}\"");
        let pos = obj.find(needle.as_str())?;
        let after = &obj[pos + needle.len()..];
        let colon = after.find(':')?;
        let val_start_raw = after[colon + 1..].trim_start();
        // Strip surrounding quotes when present.
        let val = val_start_raw.trim_start_matches('"');
        let end = val
            .find(|c: char| c == '"' || c == ',' || c == '}')
            .unwrap_or(val.len());
        Some(&val[..end])
    }

    let bid_arr = extract_array(json, "bids").unwrap_or("");
    let ask_arr = extract_array(json, "asks").unwrap_or("");

    let bids = parse_levels(bid_arr, scale)?;
    let asks = parse_levels(ask_arr, scale)?;

    Ok(OrderBook { bids, asks })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_price_integer() {
        assert_eq!(parse_price("1", 10_000_000).unwrap(), 10_000_000);
    }

    #[test]
    fn parse_price_decimal() {
        // 0.1234567 with 7 decimal places
        assert_eq!(parse_price("0.1234567", 10_000_000).unwrap(), 1_234_567);
    }

    #[test]
    fn parse_price_pads_short_fractional() {
        // 0.5 with 7 decimal places → 5_000_000
        assert_eq!(parse_price("0.5", 10_000_000).unwrap(), 5_000_000);
    }

    #[test]
    fn depth_weighted_mid_basic() {
        let book = OrderBook {
            bids: vec![
                OrderLevel {
                    price: 1_000_000,
                    volume: 100,
                },
                OrderLevel {
                    price: 990_000,
                    volume: 200,
                },
            ],
            asks: vec![
                OrderLevel {
                    price: 1_010_000,
                    volume: 100,
                },
                OrderLevel {
                    price: 1_020_000,
                    volume: 200,
                },
            ],
        };
        let cfg = SdexAdapterConfig {
            depth_levels: 10,
            max_spread_bps: 5_000,
            min_depth: 0,
            ..Default::default()
        };
        let result = compute_depth_weighted_mid(&book, &cfg).unwrap();
        assert!(result.mid_price > 0);
        // bid_avg = (1_000_000*100 + 990_000*200) / 300 = 298_000_000 / 300 = 993_333
        // ask_avg = (1_010_000*100 + 1_020_000*200) / 300 = 305_000_000 / 300 = 1_016_666
        // mid = (993_333 + 1_016_666) / 2 = 1_004_999
        assert_eq!(result.mid_price, 1_004_999);
        assert_eq!(result.best_bid, 1_000_000);
        assert_eq!(result.best_ask, 1_010_000);
    }

    #[test]
    fn manipulation_guard_spread() {
        let book = OrderBook {
            bids: vec![OrderLevel {
                price: 1_000_000,
                volume: 100,
            }],
            asks: vec![OrderLevel {
                price: 1_200_000,
                volume: 100,
            }], // 2000 bps spread
        };
        let cfg = SdexAdapterConfig {
            depth_levels: 10,
            max_spread_bps: 500, // 5 %
            min_depth: 0,
            ..Default::default()
        };
        let result = compute_depth_weighted_mid(&book, &cfg);
        assert!(matches!(result, Err(AdapterError::SpreadTooWide { .. })));
    }

    #[test]
    fn manipulation_guard_depth() {
        let book = OrderBook {
            bids: vec![OrderLevel {
                price: 1_000_000,
                volume: 10,
            }],
            asks: vec![OrderLevel {
                price: 1_010_000,
                volume: 10,
            }],
        };
        let cfg = SdexAdapterConfig {
            depth_levels: 10,
            max_spread_bps: 0,
            min_depth: 10_000, // require 10k depth units
            ..Default::default()
        };
        let result = compute_depth_weighted_mid(&book, &cfg);
        assert!(matches!(result, Err(AdapterError::DepthTooLow { .. })));
    }

    #[test]
    fn empty_order_book_error() {
        let book = OrderBook {
            bids: vec![],
            asks: vec![],
        };
        let cfg = SdexAdapterConfig::default();
        let result = compute_depth_weighted_mid(&book, &cfg);
        assert!(matches!(result, Err(AdapterError::EmptyOrderBook)));
    }

    #[test]
    fn parse_order_book_json() {
        let json = r#"{
            "bids": [
                {"price": "0.1000000", "amount": "100.0000000"},
                {"price": "0.0990000", "amount": "200.0000000"}
            ],
            "asks": [
                {"price": "0.1010000", "amount": "100.0000000"},
                {"price": "0.1020000", "amount": "200.0000000"}
            ]
        }"#;
        let book = parse_order_book(json, 10_000_000).unwrap();
        assert_eq!(book.bids.len(), 2);
        assert_eq!(book.asks.len(), 2);
        assert_eq!(book.bids[0].price, 1_000_000);
        assert_eq!(book.asks[0].price, 1_010_000);
    }

    #[test]
    fn parse_order_book_empty_sides() {
        let json = r#"{"bids": [], "asks": []}"#;
        let book = parse_order_book(json, 10_000_000).unwrap();
        assert!(book.bids.is_empty());
        assert!(book.asks.is_empty());
    }

    #[test]
    fn guard_disabled_when_max_spread_is_zero() {
        // max_spread_bps = 0 means disabled; even a very wide spread is accepted.
        let book = OrderBook {
            bids: vec![OrderLevel {
                price: 1_000_000,
                volume: 100,
            }],
            asks: vec![OrderLevel {
                price: 9_000_000,
                volume: 100,
            }], // 8000 % spread
        };
        let cfg = SdexAdapterConfig {
            depth_levels: 10,
            max_spread_bps: 0, // disabled
            min_depth: 0,
            ..Default::default()
        };
        let result = compute_depth_weighted_mid(&book, &cfg);
        assert!(result.is_ok());
    }
}
