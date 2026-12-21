use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+CryptoApiRandomGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "CryptoApiRandomGenerator", feature = "Org+BouncyCastle+Crypto+Prng+CryptoApiRandomGenerator")]
    class CryptoApiRandomGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator,
        }
        fields {
            pub rndProv: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>,
        }
        methods {
            virtual(8) fn AddSeedMaterial_Il2CppArray0(seed: __il::Gc<__il::Il2CppArray<u8>>) = "AddSeedMaterial";
            virtual(9) fn AddSeedMaterial_i64_1(seed: i64) = "AddSeedMaterial";
            ctor fn New_0();
            ctor fn New_RandomNumberGenerator1(rng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>);
            virtual(10) fn NextBytes_Il2CppArray0(bytes: __il::Gc<__il::Il2CppArray<u8>>) = "NextBytes";
            virtual(11) fn NextBytes_i32_i32_1(bytes: __il::Gc<__il::Il2CppArray<u8>>, start: i32, len: i32) = "NextBytes";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_RandomNumberGenerator1(rng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>) = ".ctor";
        }
    }
}
