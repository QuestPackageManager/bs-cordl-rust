use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+VmpcRandomGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "VmpcRandomGenerator", feature = "Org+BouncyCastle+Crypto+Prng+VmpcRandomGenerator")]
    class VmpcRandomGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator,
        }
        fields {
            pub n: u8,
            pub P: __il::Gc<__il::Il2CppArray<u8>>,
            pub s: u8,
        }
        methods {
            virtual(8) fn AddSeedMaterial_Il2CppArray0(seed: __il::Gc<__il::Il2CppArray<u8>>) = "AddSeedMaterial";
            virtual(9) fn AddSeedMaterial_i64_1(seed: i64) = "AddSeedMaterial";
            ctor fn New();
            virtual(10) fn NextBytes_Il2CppArray0(bytes: __il::Gc<__il::Il2CppArray<u8>>) = "NextBytes";
            virtual(11) fn NextBytes_i32_i32_1(bytes: __il::Gc<__il::Il2CppArray<u8>>, start: i32, len: i32) = "NextBytes";
            inst fn _ctor() = ".ctor";
        }
    }
}
