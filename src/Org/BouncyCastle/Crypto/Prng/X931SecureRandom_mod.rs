use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+X931SecureRandom")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "X931SecureRandom", feature = "Org+BouncyCastle+Crypto+Prng+X931SecureRandom")]
    class X931SecureRandom: crate::Org::BouncyCastle::Security::SecureRandom {
        fields {
            pub mPredictionResistant: bool,
            pub mRandomSource: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub mDrbg: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::X931Rng>,
        }
        methods {
            virtual(10) fn GenerateSeed(numBytes: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(randomSource: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, drbg: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::X931Rng>, predictionResistant: bool);
            virtual(9) fn NextBytes_Il2CppArray0(bytes: __il::Gc<__il::Il2CppArray<u8>>) = "NextBytes";
            virtual(13) fn NextBytes_i32_i32_1(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = "NextBytes";
            virtual(11) fn SetSeed_Il2CppArray0(seed: __il::Gc<__il::Il2CppArray<u8>>) = "SetSeed";
            virtual(12) fn SetSeed_i64_1(seed: i64) = "SetSeed";
            inst fn _ctor(randomSource: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, drbg: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::X931Rng>, predictionResistant: bool) = ".ctor";
        }
    }
}
