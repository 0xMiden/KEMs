//! Coefficients and hash of the public key for proving an encapsulation.

use crate::{
    B32, EncapsulationKey,
    algebra::{NttInverse, Polynomial},
    param::KemParams,
};
use array::typenum::Unsigned;

impl<P: KemParams> EncapsulationKey<P> {
    /// Returns the polynomials of A^T in row-major order followed by those of t.
    /// Each polynomial has 256 coefficients in `0..3329`, in increasing degree order.
    pub fn encryption_polynomials(&self) -> impl Iterator<Item = [u16; 256]> + '_ {
        let key = self.ek_pke();
        (0..P::K::USIZE)
            .flat_map(move |i| key.A_hat.0.iter().map(move |row| &row.0[i]))
            .chain(key.t_hat.0.iter())
            .map(|poly| coefficients(&poly.ntt_inverse()))
    }

    /// Returns H(ek), the hash of the encoded key under the key's hash suite.
    #[must_use]
    pub fn key_hash(&self) -> B32 {
        self.h()
    }
}

fn coefficients(poly: &Polynomial) -> [u16; 256] {
    core::array::from_fn(|i| poly.0[i].0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        DecapsulationKey, Fips202, HashSuite, KeyExport, MlKem512, Seed,
        algebra::matrix_sample_ntt, param::PkeParams,
    };
    use array::sizes::U2;

    fn assert_coefficients(actual: &[u16; 256], expected: &Polynomial) {
        for (&value, coefficient) in actual.iter().zip(&expected.0) {
            assert_eq!(value, coefficient.0);
        }
    }

    #[test]
    fn components_match_the_encoded_key() {
        let dk = DecapsulationKey::<MlKem512>::from_seed(Seed::default());
        let key = dk.encapsulation_key();
        let encoded = key.to_bytes();
        let (t, rho) = MlKem512::split_ek(&encoded);
        let transposed = matrix_sample_ntt::<U2>(rho, true);
        let t = MlKem512::decode_u12(t);
        let mut polys = key.encryption_polynomials();
        for row in transposed.0.iter().chain([&t]) {
            for poly in &row.0 {
                assert_coefficients(&polys.next().unwrap(), &poly.ntt_inverse());
            }
        }
        assert_eq!(polys.next(), None);
        assert_eq!(key.key_hash(), Fips202.h(&encoded));
    }
}
