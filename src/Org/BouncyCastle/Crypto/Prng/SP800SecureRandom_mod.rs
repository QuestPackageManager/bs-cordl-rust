use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+SP800SecureRandom")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "SP800SecureRandom", feature = "Org+BouncyCastle+Crypto+Prng+SP800SecureRandom")]
    class SP800SecureRandom: crate::Org::BouncyCastle::Security::SecureRandom {
        fields {
            pub mDrbgProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IDrbgProvider>,
            pub mPredictionResistant: bool,
            pub mRandomSource: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub mEntropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>,
            pub mDrbg: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::Drbg::ISP80090Drbg>,
        }
        methods {
            virtual(10) fn GenerateSeed(numBytes: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(randomSource: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>, drbgProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IDrbgProvider>, predictionResistant: bool);
            virtual(9) fn NextBytes_Il2CppArray0(bytes: __il::Gc<__il::Il2CppArray<u8>>) = "NextBytes";
            virtual(13) fn NextBytes_i32_i32_1(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = "NextBytes";
            virtual(16) fn Reseed(additionalInput: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(11) fn SetSeed_Il2CppArray0(seed: __il::Gc<__il::Il2CppArray<u8>>) = "SetSeed";
            virtual(12) fn SetSeed_i64_1(seed: i64) = "SetSeed";
            inst fn _ctor(randomSource: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>, drbgProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IDrbgProvider>, predictionResistant: bool) = ".ctor";
        }
    }
}
