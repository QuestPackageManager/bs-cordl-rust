use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+SecureRandom")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "SecureRandom", feature = "Org+BouncyCastle+Security+SecureRandom")]
    class SecureRandom: crate::System::Random {
        fields {
            pub generator: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator>,
        }
        methods {
            static fn CreatePrng(digestName: __il::Gc<__il::Il2CppString>, autoSeed: bool) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::DigestRandomGenerator>;
            virtual(10) fn GenerateSeed(length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance_Il2CppString0(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom> = "GetInstance";
            static fn GetInstance__cordl_bool1(algorithm: __il::Gc<__il::Il2CppString>, autoSeed: bool) -> __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom> = "GetInstance";
            static fn GetNextBytes(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetSeed(length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_0();
            ctor fn New_IRandomGenerator2(generator: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator>);
            ctor fn New_Il2CppArray1(seed: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(9) fn NextBytes_Il2CppArray0(buf: __il::Gc<__il::Il2CppArray<u8>>) = "NextBytes";
            virtual(13) fn NextBytes_i32_i32_1(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = "NextBytes";
            static fn NextCounterValue() -> i64;
            virtual(8) fn NextDouble() -> f64;
            virtual(14) fn NextInt() -> i32;
            virtual(15) fn NextLong() -> i64;
            virtual(5) fn Next_0() -> i32 = "Next";
            virtual(7) fn Next_i32_1(maxValue: i32) -> i32 = "Next";
            virtual(6) fn Next_i32_i32_2(minValue: i32, maxValue: i32) -> i32 = "Next";
            virtual(11) fn SetSeed_Il2CppArray0(seed: __il::Gc<__il::Il2CppArray<u8>>) = "SetSeed";
            virtual(12) fn SetSeed_i64_1(seed: i64) = "SetSeed";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IRandomGenerator2(generator: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator>) = ".ctor";
            inst fn _ctor_Il2CppArray1(seed: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            static fn get_Master() -> __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>;
        }
    }
}
