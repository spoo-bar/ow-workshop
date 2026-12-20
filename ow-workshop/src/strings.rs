//! Splits a `Custom String` with more than three arguments into nested ones.
//!
//! The workshop allows three arguments per `Custom String`. A longer one is
//! written as the reference scripts do: the outer string keeps the text up to
//! its third distinct placeholder, which becomes `{2}`, and a nested
//! `Custom String` in that slot holds the rest, renumbered from `{0}`.

use std::fmt::Write as _;

use crate::Value;

/// A piece of a `Custom String` text.
#[derive(Clone, Copy, PartialEq)]
enum Piece<'a> {
    Text(&'a str),
    Arg(usize),
}

/// The text and arguments to write for `Custom String(text, args...)`.
///
/// Up to three arguments are written as given. More are nested so that each
/// level has at most three, and arguments the text never uses are dropped.
pub(crate) fn lower(text: &str, args: &[Value]) -> (String, Vec<Value>) {
    if args.len() <= 3 {
        return (text.to_owned(), args.to_vec());
    }
    build(&pieces(text, args.len()), args)
}

/// Writes `pieces` as one level, nesting the rest when it uses more than three arguments.
fn build(pieces: &[Piece<'_>], args: &[Value]) -> (String, Vec<Value>) {
    let mut order: Vec<usize> = Vec::new();
    let mut cut = None;
    for (at, piece) in pieces.iter().enumerate() {
        if let Piece::Arg(index) = *piece {
            if !order.contains(&index) {
                if order.len() == 2 && new_args(&pieces[at..], &order) > 1 {
                    cut = Some(at);
                    break;
                }
                order.push(index);
            }
        }
    }
    let (head, nested) = match cut {
        Some(at) => (&pieces[..at], Some(build(&pieces[at..], args))),
        None => (pieces, None),
    };
    let mut text = String::new();
    for piece in head {
        match *piece {
            Piece::Text(t) => text.push_str(t),
            Piece::Arg(index) => {
                let slot = order.iter().position(|&i| i == index).unwrap_or_default();
                let _ = write!(text, "{{{slot}}}");
            }
        }
    }
    let mut values: Vec<Value> = order.iter().map(|&i| args[i].clone()).collect();
    if let Some((inner_text, inner_args)) = nested {
        let _ = write!(text, "{{{}}}", values.len());
        values.push(Value::CustomString {
            text: inner_text,
            args: inner_args,
        });
    }
    (text, values)
}

/// How many distinct arguments `pieces` uses that are not in `known`.
fn new_args(pieces: &[Piece<'_>], known: &[usize]) -> usize {
    let mut seen = Vec::new();
    for piece in pieces {
        if let Piece::Arg(index) = *piece {
            if !known.contains(&index) && !seen.contains(&index) {
                seen.push(index);
            }
        }
    }
    seen.len()
}

/// `text` split at `{n}` placeholders with `n < count`; any other braces are text.
fn pieces(text: &str, count: usize) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut rest = text;
    let mut offset = 0;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        let index = after[..digits].parse::<usize>().ok();
        let step = match index {
            Some(index) if index < count && after[digits..].starts_with('}') => {
                let at = offset + open;
                if start < at {
                    out.push(Piece::Text(&text[start..at]));
                }
                out.push(Piece::Arg(index));
                start = at + digits + 2;
                open + digits + 2
            }
            _ => open + 1,
        };
        offset += step;
        rest = &rest[step..];
    }
    if start < text.len() {
        out.push(Piece::Text(&text[start..]));
    }
    out
}
