use crate::parser::{Message, ParseError, Side};

pub fn format_parse_result(input: &str, parsed: Result<Message<'_>, ParseError>) -> String {
    match parsed {
        Ok(message) => format_success(message),
        Err(error) => format_failure(input, error),
    }
}

fn format_success(message: Message<'_>) -> String {
    let side = match message.side {
        Side::Buy => "buy",
        Side::Sell => "sell",
    };

    format!(
        "accepted {side} order: symbol={}, qty={}, price={}",
        message.symbol, message.qty, message.price
    )
}

fn format_failure(input: &str, error: ParseError) -> String {
    format!("rejected message `{input}`: {}", describe_error(error))
}

fn describe_error(error: ParseError) -> &'static str {
    match error {
        ParseError::InvalidFieldCount => "expected exactly four pipe-delimited fields",
        ParseError::EmptySymbol => "symbol field is empty",
        ParseError::InvalidSide => "side must be BUY or SELL",
        ParseError::InvalidQty => "quantity must be a non-negative integer",
        ParseError::InvalidPrice => "price must be a non-negative integer",
    }
}

#[cfg(test)]
mod tests {
    use super::format_parse_result;
    use crate::parser::parse_message;

    #[test]
    fn formats_success_for_humans() {
        let output = format_parse_result("IBM|BUY|100|145250", parse_message("IBM|BUY|100|145250"));
        assert!(output.contains("accepted buy order"));
        assert!(output.contains("symbol=IBM"));
    }

    #[test]
    fn formats_errors_for_humans() {
        let output = format_parse_result("IBM|BID|100|145250", parse_message("IBM|BID|100|145250"));
        assert!(output.contains("rejected message"));
        assert!(output.contains("BUY or SELL"));
    }
}
