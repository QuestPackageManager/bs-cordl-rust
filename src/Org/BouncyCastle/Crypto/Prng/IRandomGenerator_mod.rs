use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+IRandomGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "IRandomGenerator", feature = "Org+BouncyCastle+Crypto+Prng+IRandomGenerator")]
    interface IRandomGenerator, contract = IRandomGenerator_Methods {
        methods {
            virtual(0) fn AddSeedMaterial_Il2CppArray0(seed: __il::Gc<__il::Il2CppArray<u8>>) = "AddSeedMaterial";
            virtual(1) fn AddSeedMaterial_i64_1(seed: i64) = "AddSeedMaterial";
            virtual(2) fn NextBytes_Il2CppArray0(bytes: __il::Gc<__il::Il2CppArray<u8>>) = "NextBytes";
            virtual(3) fn NextBytes_i32_i32_1(bytes: __il::Gc<__il::Il2CppArray<u8>>, start: i32, len: i32) = "NextBytes";
        }
    }
}
