//! Cumulative sums, number theory, and modular arithmetic.

pub use mod_exp::mod_exp;

pub fn cum_sum<T: num::Num + Copy>(a: &[T]) -> Vec<T> {
    a.iter()
        .scan(T::zero(), |state, x| {
            *state = *state + *x;
            Some(*state)
        })
        .collect()
}

pub fn range_sum_inclusive<T: num::Num + Copy>(cum_sum: &[T], a: usize, b: usize) -> T {
    if b < a {
        T::zero()
    } else if a == 0 {
        cum_sum[b]
    } else {
        cum_sum[b] - cum_sum[a - 1]
    }
}

pub fn range_sum<T: num::Num + Copy>(cum_sum: &[T], a: usize, b: usize) -> T {
    if b > 0 {
        range_sum_inclusive(cum_sum, a, b - 1)
    } else {
        T::zero()
    }
}

pub fn lcm<T>(a: T, b: T) -> T
where
    T: std::cmp::PartialEq + num::Signed + Copy,
{
    (a * b).abs() / egcd(a, b).0
}

pub fn lcm_arr<T>(arr: &[T]) -> T
where
    T: std::cmp::PartialEq + num::Signed + Copy,
{
    arr.iter()
        .fold(T::one(), |ans, a| (*a * ans) / egcd(*a, ans).0)
}

pub fn egcd<T>(a: T, b: T) -> (T, T, T)
where
    T: std::cmp::PartialEq + num::Signed + Copy,
{
    if a == T::zero() {
        (b, T::zero(), T::one())
    } else {
        let (gcd, x, y) = egcd(b % a, a);
        (gcd, y - (b / a) * x, x)
    }
}

pub fn mod_inv<T>(x: T, n: T) -> Option<T>
where
    T: std::cmp::PartialEq + num::Signed + Copy,
{
    let (g, x, _) = egcd(x, n);
    if g == T::one() {
        Some((x % n + n) % n)
    } else {
        None
    }
}

pub fn chinese_remainder<'a, T>(residues: &[T], modulii: &'a [T]) -> Option<T>
where
    T: 'a + std::cmp::PartialEq + num::Signed + Copy + std::iter::Product<&'a T>,
{
    let prod = modulii.iter().product::<T>();

    let mut sum = T::zero();

    for (&residue, &modulus) in residues.iter().zip(modulii) {
        let p = prod / modulus;
        sum = sum + residue * mod_inv(p, modulus)? * p
    }

    Some(sum % prod)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chinese_remainder() {
        let modulii = [3, 5, 7];
        let residues = [2, 3, 2];
        assert_eq!(chinese_remainder(&residues, &modulii), Some(23));
    }
}
