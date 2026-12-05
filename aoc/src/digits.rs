//! Unsigned digit iteration and number construction in arbitrary bases.

use num::{PrimInt, Unsigned};

/// Iterates over an unsigned number's digits, most significant first.
///
/// Digits have the same type as `number`. Zero yields a single zero digit.
/// The base can be any value greater than one that fits in that type.
///
/// ```
/// use aoc::{digits, from_digits};
///
/// assert_eq!(digits(1203u32, 10).collect::<Vec<_>>(), [1, 2, 0, 3]);
/// assert_eq!(digits(255u32, 16).collect::<Vec<_>>(), [15, 15]);
///
/// let replaced = digits(1220u32, 10).map(|d| if d == 2 { 3 } else { d });
/// assert_eq!(from_digits(replaced, 10), 1330);
/// ```
///
/// # Panics
///
/// Panics if `base` is less than two.
pub fn digits<T>(mut number: T, base: T) -> impl Iterator<Item = T>
where
    T: PrimInt + Unsigned,
{
    assert!(base > T::one(), "base must be at least two");
    let mut place = T::one();
    while place <= number / base {
        place = place * base;
    }

    std::iter::from_fn(move || {
        if place == T::zero() {
            return None;
        }
        let digit = number / place;
        number = number % place;
        place = place / base;
        Some(digit)
    })
}

/// Builds an unsigned number from digits in most-significant-first order.
///
/// An empty iterator produces zero. The result uses the same unsigned integer
/// type as the digits. The result must fit in that type; overflow follows
/// normal Rust arithmetic rules.
///
/// ```
/// use aoc::{digits, from_digits};
///
/// assert_eq!(from_digits([1u32, 0, 1, 1], 2), 11);
/// assert_eq!(from_digits([15u32, 15], 16), 255);
///
/// // Express 13's binary digits as a decimal number.
/// assert_eq!(from_digits(digits(13u32, 2), 10), 1101);
/// ```
///
/// # Panics
///
/// Panics if `base` is less than two or a digit is not less than `base`.
pub fn from_digits<T>(digits: impl IntoIterator<Item = T>, base: T) -> T
where
    T: PrimInt + Unsigned,
{
    assert!(base > T::one(), "base must be at least two");
    digits.into_iter().fold(T::zero(), |number, digit| {
        assert!(digit < base, "digit must be less than the base");
        number * base + digit
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digit_order_and_zeroes() {
        assert_eq!(digits(10200u64, 10).collect::<Vec<_>>(), [1, 0, 2, 0, 0]);
        assert_eq!(digits(13u8, 2).collect::<Vec<_>>(), [1, 1, 0, 1]);
        assert_eq!(digits(255u16, 16).collect::<Vec<_>>(), [15, 15]);
        assert_eq!(digits(0usize, 10).collect::<Vec<_>>(), [0]);
        assert_eq!(from_digits([0u32, 0, 1, 2], 10), 12);
        assert_eq!(from_digits(std::iter::empty::<u32>(), 10), 0);
    }

    #[test]
    fn unsigned_round_trips() {
        fn check<T: PrimInt + Unsigned + std::fmt::Debug>(number: T) {
            for base in [2, 3, 10, 16] {
                let base = T::from(base).unwrap();
                assert_eq!(from_digits(digits(number, base), base), number);
            }
        }
        for number in 0..=u8::MAX {
            check(number);
        }
        check(u16::MAX);
        check(u32::MAX);
        check(u64::MAX);
        check(u128::MAX);
        check(usize::MAX);
    }

    #[test]
    fn replace_digits_and_change_base() {
        let replaced = digits(1220u32, 10).map(|d| if d == 2 { 3 } else { d });
        assert_eq!(from_digits(replaced, 10), 1330);
        assert_eq!(from_digits([1u32, 0, 1, 1], 2), 11);
        assert_eq!(from_digits(digits(13u32, 2), 10), 1101);
    }

    #[test]
    #[should_panic(expected = "base must be at least two")]
    fn reject_invalid_base() {
        let _ = digits(123u32, 1);
    }

    #[test]
    #[should_panic(expected = "digit must be less than the base")]
    fn reject_invalid_digit() {
        from_digits([2u32], 2);
    }
}
