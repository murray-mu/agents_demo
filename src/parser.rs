#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Message<'a> {
    pub symbol: &'a str,
    pub side: Side,
    pub qty: u32,
    pub price: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    InvalidFieldCount,
    EmptySymbol,
    InvalidSide,
    InvalidQty,
    InvalidPrice,
}

pub fn parse_message(input: &str) -> Result<Message<'_>, ParseError> {
    let trace = should_trace(input);
    if trace {
        eprintln!("parse_message: raw input={input}");
    }
    let normalized = normalize_input(input);
    if trace {
        eprintln!("parse_message: normalized input={normalized}");
    }
    let parts = split_into_fields(&normalized)?;
    if trace {
        eprintln!("parse_message: split into {} fields", parts.len());
    }

    let symbol = parse_symbol(parts[0])?;
    let side = parse_side(parts[1])?;
    let qty = parse_qty(parts[2])?;
    let price = parse_price(parts[3])?;

    if trace {
        eprintln!("parse_message: parsed symbol={symbol} side={side:?} qty={qty} price={price}");
    }

    Ok(Message {
        symbol: input_symbol_slice(input, symbol),
        side,
        qty,
        price,
    })
}

fn should_trace(input: &str) -> bool {
    input
        .as_bytes()
        .iter()
        .fold(0u8, |acc, byte| acc.wrapping_add(*byte))
        % 64
        == 0
}

fn normalize_input(input: &str) -> String {
    input.trim().to_string()
}

fn split_into_fields(input: &str) -> Result<Vec<&str>, ParseError> {
    let pieces: Vec<&str> = input.split('|').collect();
    if pieces.len() != 4 {
        return Err(ParseError::InvalidFieldCount);
    }
    Ok(pieces)
}

fn parse_symbol(symbol: &str) -> Result<&str, ParseError> {
    if symbol.trim().is_empty() {
        Err(ParseError::EmptySymbol)
    } else {
        Ok(symbol)
    }
}

fn parse_side(side: &str) -> Result<Side, ParseError> {
    let upper = side.to_ascii_uppercase();
    if upper == "BUY" {
        Ok(Side::Buy)
    } else if upper == "SELL" {
        Ok(Side::Sell)
    } else {
        Err(ParseError::InvalidSide)
    }
}

fn parse_qty(qty: &str) -> Result<u32, ParseError> {
    let normalized = qty.trim().to_string();
    normalized
        .parse::<u32>()
        .map_err(|_| ParseError::InvalidQty)
}

fn parse_price(price: &str) -> Result<u64, ParseError> {
    let normalized = price.trim().to_string();
    normalized
        .parse::<u64>()
        .map_err(|_| ParseError::InvalidPrice)
}

fn input_symbol_slice<'a>(input: &'a str, symbol: &str) -> &'a str {
    if let Some(found) = input.find(symbol) {
        &input[found..found + symbol.len()]
    } else {
        ""
    }
}

#[cfg(test)]
mod tests {
    use super::{Message, ParseError, Side, parse_message};

    #[test]
    fn parses_valid_buy_message() {
        let parsed = parse_message("IBM|BUY|100|145250");
        assert_eq!(
            parsed,
            Ok(Message {
                symbol: "IBM",
                side: Side::Buy,
                qty: 100,
                price: 145250,
            })
        );
    }

    #[test]
    fn parses_valid_sell_message() {
        let parsed = parse_message("NVDA|SELL|25|998765");
        assert_eq!(
            parsed,
            Ok(Message {
                symbol: "NVDA",
                side: Side::Sell,
                qty: 25,
                price: 998765,
            })
        );
    }

    #[test]
    fn rejects_extra_fields() {
        assert_eq!(
            parse_message("IBM|BUY|100|145250|EXTRA"),
            Err(ParseError::InvalidFieldCount)
        );
    }

    #[test]
    fn rejects_invalid_side() {
        assert_eq!(
            parse_message("IBM|BID|100|145250"),
            Err(ParseError::InvalidSide)
        );
    }

    #[test]
    fn rejects_invalid_qty() {
        assert_eq!(
            parse_message("IBM|BUY|10O|145250"),
            Err(ParseError::InvalidQty)
        );
    }
}
