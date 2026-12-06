//! Deterministic counter-based RNG keyed by `(run_seed, episode_id, domain, counter)`.
//!
//! Zero hidden state outside `Header64`: every random draw or shuffle is a pure
//! function of the counter state, ensuring bit-identical replay across `1` vs `N`
//! threads and exact correspondence with `Chance` nodes.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RngDomain {
    SetupShuffle = 1,
    DeckShuffle = 2,
    CoinFlip = 3,
    RandomDiscard = 4,
    OpeningSeat = 5,
    DrawChoice = 6,
}

#[inline]
const fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Pure keyed hash producing a 64-bit uniform pseudo-random word.
#[inline]
pub const fn keyed_u64(run_seed: u64, episode_id: u64, domain: RngDomain, counter: u64) -> u64 {
    let mut h = splitmix64(run_seed ^ 0xA076_1D64_78BD_642F);
    h = splitmix64(h ^ episode_id.wrapping_mul(0xE703_7ED1_A0B4_28DB));
    h = splitmix64(h ^ ((domain as u64).wrapping_shl(56) ^ counter));
    splitmix64(h)
}

/// Unbiased bounded integer in `0..bound` (Lemire's fast range / rejectionless
/// fallback using extra counter mixing on rare threshold collisions).
#[inline]
pub fn keyed_bounded(
    run_seed: u64,
    episode_id: u64,
    domain: RngDomain,
    counter: &mut u64,
    bound: u64,
) -> u64 {
    debug_assert!(bound > 0);
    if bound == 1 {
        *counter = counter.wrapping_add(1);
        return 0;
    }
    let threshold = bound.wrapping_neg() % bound;
    loop {
        let r = keyed_u64(run_seed, episode_id, domain, *counter);
        *counter = counter.wrapping_add(1);
        if r >= threshold {
            return r % bound;
        }
    }
}

/// Deterministic Fisher-Yates shuffle over a mutable slice.
pub fn deterministic_shuffle<T>(
    slice: &mut [T],
    run_seed: u64,
    episode_id: u64,
    domain: RngDomain,
    counter: &mut u64,
) {
    let n = slice.len();
    if n <= 1 {
        return;
    }
    for i in (1..n).rev() {
        let j = keyed_bounded(run_seed, episode_id, domain, counter, (i + 1) as u64) as usize;
        slice.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyed_rng_is_deterministic_and_domain_separated() {
        let a = keyed_u64(42, 7, RngDomain::CoinFlip, 0);
        let b = keyed_u64(42, 7, RngDomain::CoinFlip, 0);
        let c = keyed_u64(42, 7, RngDomain::DeckShuffle, 0);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn shuffle_is_permutation_and_deterministic() {
        let mut a = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        let mut b = a;
        let mut ca = 0u64;
        let mut cb = 0u64;
        deterministic_shuffle(&mut a, 123, 456, RngDomain::SetupShuffle, &mut ca);
        deterministic_shuffle(&mut b, 123, 456, RngDomain::SetupShuffle, &mut cb);
        assert_eq!(a, b);
        assert_eq!(ca, cb);
        a.sort_unstable();
        assert_eq!(a, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }
}
