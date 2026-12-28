//! A custom suite must replace every hash, including calls that the standard suite batches.

use core::cell::Cell;
use hex_literal::hex;
use miden_ml_kem::{
    B32, Decapsulate, DecapsulationKey, EncapsulationKey, Fips202, HashSuite, Kem, KeyExport,
    MlKem512, ParameterSet, Seed,
};
use sha3::{Digest, Sha3_256};
use shake::{ExtendableOutput, Shake128, Shake128Reader, Shake256, Update, XofReader};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, PartialOrd, Ord)]
struct Custom512;

impl ParameterSet for Custom512 {
    type K = <MlKem512 as ParameterSet>::K;
    type Eta1 = <MlKem512 as ParameterSet>::Eta1;
    type Eta2 = <MlKem512 as ParameterSet>::Eta2;
    type Du = <MlKem512 as ParameterSet>::Du;
    type Dv = <MlKem512 as ParameterSet>::Dv;

    fn hash_suite() -> impl HashSuite {
        Prefixed
    }
}

impl Kem for Custom512 {
    type DecapsulationKey = DecapsulationKey<Self>;
    type EncapsulationKey = EncapsulationKey<Self>;
    type CiphertextSize = <MlKem512 as Kem>::CiphertextSize;
    type SharedKeySize = <MlKem512 as Kem>::SharedKeySize;
}

thread_local! {
    static XOF_CALLS: Cell<usize> = const { Cell::new(0) };
}

/// The functions of FIPS 203, each with its own byte prepended to its input: 1 for G, 2 for H,
/// 3 for J, 4 for PRF and 5 for XOF.
struct Prefixed;

fn prefixed(prefix: u8, inputs: &[&[u8]]) -> Vec<u8> {
    let mut bytes = vec![prefix];
    inputs
        .iter()
        .for_each(|input| bytes.extend_from_slice(input));
    bytes
}

impl HashSuite for Prefixed {
    type Xof = Shake128Reader;

    fn g(&self, inputs: &[&[u8]]) -> (B32, B32) {
        Fips202.g(&[&prefixed(1, inputs)])
    }

    fn h(&self, input: &[u8]) -> B32 {
        Fips202.h(&prefixed(2, &[input]))
    }

    fn j(&self, inputs: &[&[u8]]) -> B32 {
        Fips202.j(&[&prefixed(3, inputs)])
    }

    fn prf(&self, seed: &B32, nonce: u8, output: &mut [u8]) {
        let mut shake = Shake256::default();
        shake.update(&prefixed(4, &[seed, &[nonce]]));
        shake.finalize_xof().read(output);
    }

    fn xof(&self, rho: &B32, i: u8, j: u8) -> Self::Xof {
        XOF_CALLS.set(XOF_CALLS.get() + 1);
        let mut shake = Shake128::default();
        shake.update(&prefixed(5, &[rho, &[i, j]]));
        shake.finalize_xof()
    }
}

#[test]
fn custom_suite_matches_known_answers() {
    // Known answers for ML-KEM-512 with the prefixed hash suite and all-zero inputs d, z and m.
    // An independent implementation generated these values. The encapsulation key and
    // ciphertext are compared by their SHA3-256 digests.
    const EK_DIGEST: [u8; 32] =
        hex!("82dc92995de297649b1065879a9bebefd2f4330400d6512203129871fbdd3a37");
    const CT_DIGEST: [u8; 32] =
        hex!("1a299c2f75f519a0f8645145adb64c08a4723243c4a273c06d0a346cd4844ce3");
    const SHARED_KEY: [u8; 32] =
        hex!("9e7eae6a1cbac690a59d013aa465da115c26b6ce47cd797f5f1e3f0510128b15");
    const REJECTED_KEY: [u8; 32] =
        hex!("65b25d4657d3593ee0adc15fd67db6d089222bddc48080fe90d42951e27e3240");

    let dk = DecapsulationKey::<Custom512>::from_seed(Seed::default());
    let encoded = dk.encapsulation_key().to_bytes();
    assert_eq!(Sha3_256::digest(encoded).as_slice(), EK_DIGEST);

    let ek = EncapsulationKey::<Custom512>::new(&encoded).unwrap();
    let (mut ct, shared_key) = ek.encapsulate_deterministic(&B32::default());
    assert_eq!(Sha3_256::digest(ct).as_slice(), CT_DIGEST);
    assert_eq!(shared_key.as_slice(), SHARED_KEY);
    assert_eq!(dk.decapsulate(&ct), shared_key);

    ct[0] ^= 1;
    assert_eq!(dk.decapsulate(&ct).as_slice(), REJECTED_KEY);
}

#[cfg(feature = "encapsulation-components")]
#[test]
fn key_hash_uses_the_custom_suite() {
    let dk = DecapsulationKey::<Custom512>::from_seed(Seed::default());
    let ek = dk.encapsulation_key();
    assert_eq!(ek.key_hash(), Prefixed.h(&ek.to_bytes()));
}

#[test]
fn imported_key_caches_the_matrix_with_alloc() {
    let dk = DecapsulationKey::<Custom512>::from_seed(Seed::default());
    let encoded = dk.encapsulation_key().to_bytes();
    XOF_CALLS.set(0);
    let ek = EncapsulationKey::<Custom512>::new(&encoded).unwrap();
    let import = XOF_CALLS.replace(0);
    let _ = ek.encapsulate_deterministic(&B32::default());
    let encryption = XOF_CALLS.get();

    // The matrix of ML-KEM-512 has 4 entries. Without alloc, each encryption expands it.
    let expected = if cfg!(feature = "alloc") {
        (4, 0)
    } else {
        (0, 4)
    };
    assert_eq!((import, encryption), expected);
}
