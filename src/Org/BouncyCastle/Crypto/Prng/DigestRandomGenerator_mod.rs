use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+DigestRandomGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "DigestRandomGenerator", feature = "Org+BouncyCastle+Crypto+Prng+DigestRandomGenerator")]
    class DigestRandomGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator,
        }
        fields {
            pub stateCounter: i64,
            pub seedCounter: i64,
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub state: __il::Gc<__il::Il2CppArray<u8>>,
            pub seed: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            CYCLE_COUNT: i64 = 10i64;
        }
        methods {
            inst fn AddSeedMaterial_Il2CppArray0(inSeed: __il::Gc<__il::Il2CppArray<u8>>) = "AddSeedMaterial";
            inst fn AddSeedMaterial_i64_1(rSeed: i64) = "AddSeedMaterial";
            inst fn CycleSeed();
            inst fn DigestAddCounter(seedVal: i64);
            inst fn DigestDoFinal(result: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn DigestUpdate(inSeed: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn GenerateState();
            ctor fn New(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            inst fn NextBytes_Il2CppArray0(bytes: __il::Gc<__il::Il2CppArray<u8>>) = "NextBytes";
            inst fn NextBytes_i32_i32_1(bytes: __il::Gc<__il::Il2CppArray<u8>>, start: i32, len: i32) = "NextBytes";
            inst fn _ctor(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
        }
    }
}
