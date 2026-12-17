//! The parallel samplers build SHAKE states directly, so only the built-in FIPS 202
//! suite can use them. Other suites supply the bytes to the same polynomial samplers.

use crate::{
    B32, Fips202, HashSuite,
    algebra::{self, NttMatrix, NttVector, Vector, sample_ntt, sample_poly_cbd},
    crypto::PrfOutput,
    param::CbdSamplingSize,
};
use array::{Array, ArraySize};
use core::any::TypeId;
use module_lattice::Truncate;

fn is_fips202<S: HashSuite>(_: &S) -> bool {
    TypeId::of::<S>() == TypeId::of::<Fips202>()
}

pub(crate) fn matrix<K: ArraySize>(hashes: &impl HashSuite, rho: &B32) -> NttMatrix<K> {
    if is_fips202(hashes) {
        return algebra::matrix_sample_ntt(rho, false);
    }

    NttMatrix::new(Array::from_fn(|i| {
        NttVector::new(Array::from_fn(|j| {
            let mut xof = hashes.xof(rho, Truncate::truncate(j), Truncate::truncate(i));
            sample_ntt(&mut xof)
        }))
    }))
}

pub(crate) fn noise<Eta: CbdSamplingSize, K: ArraySize>(
    hashes: &impl HashSuite,
    seed: &B32,
    start: u8,
) -> Vector<K> {
    if is_fips202(hashes) {
        return algebra::sample_poly_vec_cbd::<Eta, K>(seed, start);
    }

    Vector::new(Array::from_fn(|i| {
        let offset: u8 = Truncate::truncate(i);
        sample_poly_cbd::<Eta>(&prf::<Eta>(hashes, seed, start + offset))
    }))
}

pub(crate) fn prf<Eta: CbdSamplingSize>(
    hashes: &impl HashSuite,
    seed: &B32,
    nonce: u8,
) -> PrfOutput<Eta> {
    let mut bytes = PrfOutput::<Eta>::default();
    hashes.prf(seed, nonce, &mut bytes);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra::Elem;
    use array::sizes::{U2, U3};

    struct Pattern;

    impl HashSuite for Pattern {
        type Xof = <Fips202 as HashSuite>::Xof;

        fn prf(&self, _: &B32, nonce: u8, output: &mut [u8]) {
            output.fill(0);
            match nonce {
                0 => output[0] = 0b0000_0111,
                1 => output[output.len() - 1] = 0b1000_0000,
                _ => unreachable!(),
            }
        }

        fn g(&self, _: &[&[u8]]) -> (B32, B32) {
            unreachable!()
        }

        fn h(&self, _: &[u8]) -> B32 {
            unreachable!()
        }

        fn j(&self, _: &[&[u8]]) -> B32 {
            unreachable!()
        }

        fn xof(&self, _: &B32, _: u8, _: u8) -> Self::Xof {
            unreachable!()
        }
    }

    #[test]
    fn noise_uses_custom_prf_bytes() {
        let seed = B32::default();
        // The low three bits contribute 2 - 1 for eta = 2 and 3 - 0 for eta = 3.
        // The last bit contributes -1 to the final coefficient in both cases.
        let mut expected = Vector::<U2>::default();
        expected.0[0].0[0] = Elem::new(1);
        expected.0[1].0[255] = Elem::new(3328);
        assert_eq!(noise::<U2, U2>(&Pattern, &seed, 0), expected);
        expected.0[0].0[0] = Elem::new(3);
        assert_eq!(noise::<U3, U2>(&Pattern, &seed, 0), expected);
    }
}
