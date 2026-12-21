//! Meaning as geometry, made binary. A vector (of a shot, a face, a voice, a sound) becomes 512 bits, its signs,
//! and two are compared with XOR and a count of ones: tens of millions of comparisons a second.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Code(pub [u64; 8]);

impl Code {
    /// The signs of the first 512 numbers of a vector whose numbers lie around zero, as a model's do.
    pub fn signs(v: &[f32]) -> Code {
        let mut c = [0u64; 8];
        v.iter().take(512).enumerate().filter(|(_, &x)| x > 0.0).for_each(|(i, _)| c[i / 64] |= 1 << (i % 64));
        Code(c)
    }
    /// For any vector: 512 fixed random directions, one bit for each side (SimHash). Close vectors share most bits.
    pub fn simhash(v: &[f32]) -> Code {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut sums = [0f32; 512];
        for &x in v {
            for s in sums.iter_mut() {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                *s += if seed & 1 == 1 { x } else { -x };
            }
        }
        Code::signs(&sums)
    }
    pub fn distance(&self, o: &Code) -> u32 {
        self.0.iter().zip(&o.0).map(|(a, b)| (a ^ b).count_ones()).sum()
    }
    /// For each bit, what most of `codes` say.
    pub fn majority(codes: &[Code]) -> Code {
        let mut c = [0u64; 8];
        for i in 0..512 {
            let ones = codes.iter().filter(|k| k.0[i / 64] >> (i % 64) & 1 == 1).count();
            if ones * 2 > codes.len() {
                c[i / 64] |= 1 << (i % 64)
            }
        }
        Code(c)
    }
}

pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let norm = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>().sqrt();
    dot / (norm(a) * norm(b)).max(1e-9)
}
