use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+ReversedWindowGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "ReversedWindowGenerator", feature = "Org+BouncyCastle+Crypto+Prng+ReversedWindowGenerator")]
    class ReversedWindowGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator,
        }
        fields {
            pub generator: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator>,
            pub window: __il::Gc<__il::Il2CppArray<u8>>,
            pub windowCount: i32,
        }
        methods {
            virtual(8) fn AddSeedMaterial_Il2CppArray0(seed: __il::Gc<__il::Il2CppArray<u8>>) = "AddSeedMaterial";
            virtual(9) fn AddSeedMaterial_i64_1(seed: i64) = "AddSeedMaterial";
            ctor fn New(generator: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator>, windowSize: i32);
            virtual(10) fn NextBytes_Il2CppArray0(bytes: __il::Gc<__il::Il2CppArray<u8>>) = "NextBytes";
            virtual(11) fn NextBytes_i32_i32_1(bytes: __il::Gc<__il::Il2CppArray<u8>>, start: i32, len: i32) = "NextBytes";
            inst fn _ctor(generator: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator>, windowSize: i32) = ".ctor";
            inst fn doNextBytes(bytes: __il::Gc<__il::Il2CppArray<u8>>, start: i32, len: i32);
        }
    }
}
