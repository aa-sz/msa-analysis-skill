use crate::core::error::CliError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OneBasedRange {
    pub start_0: usize,
    pub end_exclusive: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OneBasedSpan {
    Index(usize),
    Range(OneBasedRange),
}

pub fn parse_one_based_range(input: &str, label: &str) -> Result<OneBasedRange, CliError> {
    let trimmed = input.trim();
    let (start_text, end_text) = trimmed
        .split_once('-')
        .ok_or_else(|| invalid_range(label, "expected START-END"))?;

    let start_1 = parse_positive_usize(start_text, label)?;
    let end_1 = parse_positive_usize(end_text, label)?;

    if end_1 < start_1 {
        return Err(invalid_range(
            label,
            "end must be greater than or equal to start",
        ));
    }

    Ok(OneBasedRange {
        start_0: start_1 - 1,
        end_exclusive: end_1,
    })
}

pub fn parse_one_based_index(input: &str, label: &str) -> Result<usize, CliError> {
    Ok(parse_positive_usize(input, label)? - 1)
}

pub fn parse_one_based_span(input: &str, label: &str) -> Result<OneBasedSpan, CliError> {
    if input.contains('-') {
        parse_one_based_range(input, label).map(OneBasedSpan::Range)
    } else {
        parse_one_based_index(input, label).map(OneBasedSpan::Index)
    }
}

fn parse_positive_usize(input: &str, label: &str) -> Result<usize, CliError> {
    let value = input
        .trim()
        .parse::<usize>()
        .map_err(|_| invalid_range(label, "expected positive integers"))?;
    if value == 0 {
        return Err(invalid_range(label, "indices are 1-based and must be >= 1"));
    }
    Ok(value)
}

fn invalid_range(label: &str, reason: &str) -> CliError {
    CliError::InvalidArgument(format!("{label} is invalid: {reason}"))
}
