//! The numbers that become literals of the datatype `xsd:integer`.

use core::fmt;

/// A whole number, as [`Document::integer`](crate::Document::integer) and
/// [`Document::get_integer`](crate::Document::get_integer) take it.
///
/// A program passes its number as it is and never names this type. Every integer type of Rust converts into it but [`u128`],
/// whose largest numbers do not fit. A `bool` does not, because its literal has the datatype `xsd:boolean`.
///
/// ```
/// use lekton_rdf::Document;
///
/// let mut document = Document::new();
/// let names = ["Alice", "Bob"];
/// let count = document.integer(names.len())?;
/// assert_eq!(document.integer(2)?, count);
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// ```compile_fail
/// let truth = lekton_rdf::Document::new().integer(true);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Integer(i128);

/// The canonical text of an `xsd:integer` (XML Schema 1.1 Part 2 section 3.4.13), with no plus sign and no zeros in front.
impl fmt::Display for Integer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

/// The same number.
impl From<i8> for Integer {
    fn from(value: i8) -> Integer {
        Integer(value.into())
    }
}

/// The same number.
impl From<i16> for Integer {
    fn from(value: i16) -> Integer {
        Integer(value.into())
    }
}

/// The same number.
impl From<i32> for Integer {
    fn from(value: i32) -> Integer {
        Integer(value.into())
    }
}

/// The same number.
impl From<i64> for Integer {
    fn from(value: i64) -> Integer {
        Integer(value.into())
    }
}

/// The same number.
impl From<i128> for Integer {
    fn from(value: i128) -> Integer {
        Integer(value)
    }
}

/// The same number.
impl From<isize> for Integer {
    fn from(value: isize) -> Integer {
        Integer(value as i128)
    }
}

/// The same number.
impl From<u8> for Integer {
    fn from(value: u8) -> Integer {
        Integer(value.into())
    }
}

/// The same number.
impl From<u16> for Integer {
    fn from(value: u16) -> Integer {
        Integer(value.into())
    }
}

/// The same number.
impl From<u32> for Integer {
    fn from(value: u32) -> Integer {
        Integer(value.into())
    }
}

/// The same number.
impl From<u64> for Integer {
    fn from(value: u64) -> Integer {
        Integer(value.into())
    }
}

/// The same number.
impl From<usize> for Integer {
    fn from(value: usize) -> Integer {
        Integer(value as i128)
    }
}
