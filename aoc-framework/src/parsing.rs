//! Utility functions and errors for parsing input.

use std::iter::{Enumerate, Peekable};
use std::num::TryFromIntError;
use std::str::{FromStr, Lines};

use thiserror::Error;

use crate::DynamicError;

/// A string parsing error with context of the string that was being parsed.
#[derive(Error, Debug)]
#[error("failed to parse string: {string:?}")]
pub struct StrParseContextError {
    /// The string that was being parsed.
    pub string: String,
    source: DynamicError,
}

impl StrParseContextError {
    /// Create a string parse context error with a source error that can be converted to a
    /// [`DynamicError`] and the string that caused the error.
    pub fn new(source: impl Into<DynamicError>, string: impl Into<String>) -> Self {
        Self {
            string: string.into(),
            source: source.into(),
        }
    }
}

/// Parse a string slice into another type, with any error tracking the string as context.
///
/// # Errors
///
/// Will return a [`StrParseContextError`] with the given string as context and the source error
/// if it's not possible to parse the string into the desired type.
pub fn parse_string_with_context<F>(string: &str) -> Result<F, StrParseContextError>
where
    F: FromStr,
    F::Err: Into<DynamicError>,
{
    F::from_str(string).map_err(|source| StrParseContextError::new(source, string))
}

/// String extension trait for parsing with errors tracking context.
pub trait StrParseContextExt {
    /// Parse the string slice into another type, with any error tracking the string as context.
    ///
    /// # Errors
    ///
    /// Will return a [`StrParseContextError`] with this string as context and the source error
    /// if it's not possible to parse the string into the desired type.
    fn parse_with_context<F>(&self) -> Result<F, StrParseContextError>
    where
        F: FromStr,
        F::Err: Into<DynamicError>;
}

impl StrParseContextExt for str {
    fn parse_with_context<F>(&self) -> Result<F, StrParseContextError>
    where
        F: FromStr,
        F::Err: Into<DynamicError>,
    {
        parse_string_with_context(self)
    }
}

/// An unexpected character could not parse.
///
/// Typically a type for [`TryFrom<char>::Error`].
#[derive(Error, Debug)]
#[error("unexpected character")]
pub struct UnexpectedChar;

/// A character conversion error with context of the character that was being converted.
#[derive(Error, Debug)]
#[error("failed to convert char: {ch:?}")]
pub struct TryFromCharContextError<E>
where
    E: std::error::Error,
{
    /// The character that was being converted.
    pub ch: char,
    source: E,
}

impl<E> TryFromCharContextError<E>
where
    E: std::error::Error,
{
    /// Create an error with a given source error and the character that caused the error.
    pub fn new(source: E, ch: char) -> Self {
        Self { ch, source }
    }
}

/// Convert a character into another type, with any error tracking the character as context.
///
/// # Errors
///
/// Will return a [`TryFromCharContextError`] with the given character as context and the source
/// error if it's not possible to convert the character into the desired type.
pub fn convert_char_with_context<T>(ch: char) -> Result<T, TryFromCharContextError<T::Error>>
where
    T: TryFrom<char>,
    T::Error: std::error::Error,
{
    T::try_from(ch).map_err(|source| TryFromCharContextError::new(source, ch))
}

/// A line in an input string caused a parsing error.
#[derive(Error, Debug)]
#[error("failure parsing line {}", .line_index.saturating_add(1))]
pub struct InvalidLine {
    /// The line index, zero based.
    /// This will be formatted to a one-based number for display.
    pub line_index: usize,
    source: DynamicError,
}

impl InvalidLine {
    /// Create an invalid line error with a source error that can be converted to a
    /// [`DynamicError`] and a line index.
    pub fn new(source: impl Into<DynamicError>, line_index: usize) -> Self {
        Self {
            line_index,
            source: source.into(),
        }
    }
}

/// Parse input lines to an iterator of results.
///
/// # Arguments
/// - `input` - The input string to parse.
/// - `parser` - A closure that takes a line's index and string, returning a result.
///
/// # Errors
///
/// If parsing a line fails, its error is tracked as the source of an [`InvalidLine`] error.
///
/// # Returns
///
/// An iterator of parsing results for each line.
pub fn parse_input_lines<T, F, E>(
    input: &str,
    mut parser: F,
) -> impl Iterator<Item = Result<T, InvalidLine>>
where
    F: FnMut(usize, &str) -> Result<T, E>,
    E: Into<DynamicError>,
{
    input
        .lines()
        .enumerate()
        .map(move |(index, line)| parser(index, line).map_err(|e| InvalidLine::new(e, index)))
}

/// A utility to scan through lines of input, supporting processing of individual lines or blocks
/// separated by empty lines.
pub struct InputScanner<'a> {
    lines: Peekable<Enumerate<Lines<'a>>>,
    last_index: Option<usize>,
}

impl<'a> InputScanner<'a> {
    /// Create a scanner from an input string.
    #[must_use]
    pub fn new(input: &'a str) -> Self {
        Self {
            lines: input.lines().enumerate().peekable(),
            last_index: None,
        }
    }

    /// Test that a line is effectively empty.
    fn is_empty_line(line: &str) -> bool {
        line.trim().is_empty()
    }

    /// Consume the next line, while also updating the last index.
    fn consume_line(&mut self) {
        if let Some((line_index, _)) = self.lines.next() {
            self.last_index = Some(line_index);
        }
    }

    /// Get the line index of the last line recently consumed by the scanner.
    ///
    /// # Returns
    ///
    /// The line index is returned in a `Some`. If the scanner has not consumed any lines, returns
    /// `None`.
    #[must_use]
    pub fn last_line_index_consumed(&self) -> Option<usize> {
        self.last_index
    }

    /// Advances past any empty or whitespace-only lines.
    ///
    /// The next non-empty line encountered will _not_ be consumed. Only empty lines are consumed.
    ///
    /// # Returns
    ///
    /// The line index and string of the next non-empty line is returned in a tuple in a `Some`.
    /// If all remaining lines were empty or there are no more lines to scan, returns `None`.
    pub fn skip_empty(&mut self) -> Option<(usize, &'a str)> {
        while let Some(&(index, line)) = self.lines.peek() {
            if Self::is_empty_line(line) {
                self.consume_line();
            } else {
                return Some((index, line));
            }
        }
        None
    }

    /// Skip any number of empty lines then consume & parse the next line.
    ///
    /// Useful for scanning the first line of a block.
    ///
    /// # Arguments
    /// - `parser` - A closure that takes a line's index and string, returning a result.
    ///
    /// # Errors
    ///
    /// If parsing fails, its error is tracked as the source of an [`InvalidLine`] error.
    ///
    /// # Returns
    ///
    /// Returns `Some` containing the successful result of parsing.
    /// If the remaining lines scanned were empty or there are no more lines to scan, returns
    /// `None`.
    pub fn next_item<T, F, E>(&mut self, mut parser: F) -> Result<Option<T>, InvalidLine>
    where
        F: FnMut(usize, &str) -> Result<T, E>,
        E: Into<DynamicError>,
    {
        if let Some((index, line)) = self.skip_empty() {
            self.consume_line();

            return parser(index, line)
                .map(Some)
                .map_err(|e| InvalidLine::new(e, index));
        }
        Ok(None)
    }

    /// Consume and parse the next line _only_ if it is not empty.
    ///
    /// If the next line is empty, the line will not be consumed.
    /// Useful for detecting the end of a block.
    ///
    /// # Arguments
    /// - `parser` - A closure that takes a line's index and string, returning a result.
    ///
    /// # Errors
    ///
    /// If parsing fails, its error is tracked as the source of an [`InvalidLine`] error.
    ///
    /// # Returns
    ///
    /// Returns `Some` containing the successful result of parsing.
    /// If the next line was empty or there are no more lines to scan, returns `None`.
    pub fn next_in_sequence<T, F, E>(&mut self, mut parser: F) -> Result<Option<T>, InvalidLine>
    where
        F: FnMut(usize, &str) -> Result<T, E>,
        E: Into<DynamicError>,
    {
        if let Some(&(index, line)) = self.lines.peek() {
            if Self::is_empty_line(line) {
                return Ok(None);
            }
            self.consume_line();

            return parser(index, line)
                .map(Some)
                .map_err(|e| InvalidLine::new(e, index));
        }
        Ok(None)
    }

    /// Parse a sequence of non-empty lines, collecting into a vector.
    ///
    /// Parsing stops after an empty line is found, but does _not_ consume the empty line.
    ///
    /// # Errors
    ///
    /// If parsing a line fails, its error is tracked as the source of an [`InvalidLine`] error.
    ///
    /// # Returns
    ///
    /// Returns a vector of items parsed.
    /// If the next line was empty or there are no more lines to scan, vector will be empty.
    pub fn collect_sequence<T, F, E>(&mut self, mut parser: F) -> Result<Vec<T>, InvalidLine>
    where
        F: FnMut(usize, &str) -> Result<T, E>,
        E: Into<DynamicError>,
    {
        let mut results = Vec::new();
        while let Some(&(index, line)) = self.lines.peek() {
            if Self::is_empty_line(line) {
                break;
            }
            self.consume_line();

            let item = parser(index, line).map_err(|e| InvalidLine::new(e, index))?;
            results.push(item);
        }
        Ok(results)
    }
}

/// An error occurred when parsing a character grid.
///
/// Grid parsing is complex to make a utility parser for, but it has a common pattern of pre-work,
/// parsing with [`parse_input_lines`] or [`InputScanner::collect_sequence`], and post-work. These
/// are some common errors when parsing.
#[derive(Error, Debug)]
pub enum ParseCharGridError {
    /// A value reflective of a line index failed to convert to another integer type for a
    /// coordinate value.
    ///
    /// This commonly is mapped from an error when trying to construct another integer type from
    /// the `usize` of a line index or `input.lines().count()`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use aoc_framework::parsing::{ParseCharGridError};
    /// #
    /// # fn parse(input: &str) -> Result<i32, ParseCharGridError> {
    /// let height = i32::try_from(input.lines().count())
    ///     .map_err(ParseCharGridError::LineIndexOverflow)?;
    /// #    Ok(height)
    /// # }
    /// ```
    ///
    /// ```
    /// # use aoc_framework::parsing::{ParseCharGridError};
    /// #
    /// # fn parse(input: &str) -> Result<(), ParseCharGridError> {
    /// for (line_index, line) in input.lines().enumerate() {
    ///     let y = i32::try_from(line_index).map_err(ParseCharGridError::LineIndexOverflow)?;
    /// }
    /// #    Ok(())
    /// # }
    /// ```
    #[error("too many lines to represent in a coordinate")]
    LineIndexOverflow(#[source] TryFromIntError),

    /// A value reflective of a character index failed to convert to another integer type for a
    /// coordinate value.
    ///
    /// This commonly is mapped from an error when trying to construct another integer type from
    /// the `usize` of a character index or `line.chars().count()`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use aoc_framework::parsing::{ParseCharGridError};
    /// #
    /// # fn parse(input: &str) -> Result<i32, ParseCharGridError> {
    /// let first_line_char_count = input.lines().next().map_or(0, |line| line.chars().count());
    /// let width =
    ///     i32::try_from(first_line_char_count).map_err(ParseCharGridError::CharIndexOverflow)?;
    /// #    Ok(width)
    /// # }
    /// ```
    ///
    /// ```
    /// # use aoc_framework::parsing::{ParseCharGridError};
    /// #
    /// # fn parse(line: &str) -> Result<(), ParseCharGridError> {
    /// for (ch_idx, ch) in line.char_indices() {
    ///     let x = i32::try_from(ch_idx).map_err(ParseCharGridError::CharIndexOverflow)?;
    /// }
    /// #    Ok(())
    /// # }
    /// ```
    #[error("too many characters to represent in a coordinate")]
    CharIndexOverflow(#[source] TryFromIntError),

    /// A mismatch was found for the character count of a line versus what was expected.
    ///
    /// Relevant when enforcing a rectangular grid where all lines must be equal in character
    /// count. Commonly the first line's character count is used as the expected count.
    #[error(
        "expected grid width to be {expected} characters across line, but found character count {found}"
    )]
    GridWidthMismatch { expected: usize, found: usize },

    #[error("expected grid height to be {expected} lines, but found line count {found}")]
    GridHeightMismatch { expected: usize, found: usize },

    /// A character in the grid is invalid.
    #[error("invalid character in grid: {0:?}")]
    InvalidChar(char),
}
