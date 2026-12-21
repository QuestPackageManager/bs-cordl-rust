use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+Drbg+HashSP800Drbg")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng.Drbg", "HashSP800Drbg", feature = "Org+BouncyCastle+Crypto+Prng+Drbg+HashSP800Drbg")]
    class HashSP800Drbg: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Prng::Drbg::ISP80090Drbg,
        }
        fields {
            pub mDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub mEntropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>,
            pub mSecurityStrength: i32,
            pub mSeedLength: i32,
            pub mV: __il::Gc<__il::Il2CppArray<u8>>,
            pub mC: __il::Gc<__il::Il2CppArray<u8>>,
            pub mReseedCounter: i64,
        }
        methods {
            inst fn AddTo(longer: __il::Gc<__il::Il2CppArray<u8>>, shorter: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn DoHash(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Generate(output: __il::Gc<__il::Il2CppArray<u8>>, additionalInput: __il::Gc<__il::Il2CppArray<u8>>, predictionResistant: bool) -> i32;
            inst fn GetEntropy() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Hash(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, securityStrength: i32, entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>, personalizationString: __il::Gc<__il::Il2CppArray<u8>>, nonce: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Reseed(additionalInput: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, securityStrength: i32, entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>, personalizationString: __il::Gc<__il::Il2CppArray<u8>>, nonce: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_BlockSize() -> i32;
            inst fn hashgen(input: __il::Gc<__il::Il2CppArray<u8>>, lengthInBits: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
