use std::hint::black_box;
use std::time::{Duration, Instant};

const WORDS: usize = 352;
const DIRTY: usize = 4;

#[derive(Default)]
struct Record {
    offsets: [u16; DIRTY],
    values: [u64; DIRTY],
}

pub(super) const RECORD_BYTES: usize = size_of::<Record>();

// Synthetic best case: the writer knows four distinct offsets without a scan,
// deduplication, or engine instrumentation. Never touches real match state.
pub(super) fn time<const SPARSE: bool>(edges: u64) -> (Duration, u64) {
    let mut words = [0_u64; WORDS];
    let mut record = Record::default();
    let mut checksum = 1_u64;
    let start = Instant::now();
    for edge in 0..edges {
        let base = (edge % WORDS as u64) as usize;
        let mut snapshot = None;
        if !SPARSE {
            snapshot = Some(words);
        }
        for n in 0..DIRTY {
            let index = (base + 73 * n) % WORDS;
            if SPARSE {
                record.offsets[n] = index as u16;
                record.values[n] = words[index];
            }
            words[index] ^= checksum.wrapping_add(edge).wrapping_add(n as u64 + 1);
        }
        checksum = checksum
            .rotate_left(3)
            .wrapping_add(black_box(&mut words)[base]);
        if let Some(image) = &snapshot {
            words.copy_from_slice(black_box(image));
        } else {
            let record = black_box(&record);
            for n in (0..DIRTY).rev() {
                words[usize::from(record.offsets[n])] = record.values[n];
            }
        }
        black_box(&words);
    }
    let elapsed = start.elapsed();
    assert_eq!(words, [0; WORDS]);
    (elapsed, checksum)
}

#[cfg(test)]
mod tests {
    #[test]
    fn model_undo_matches_full_copy() {
        assert_eq!(super::time::<false>(731).1, super::time::<true>(731).1);
    }
}
