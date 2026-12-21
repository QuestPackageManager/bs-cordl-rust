use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+ThreadedSeedGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "ThreadedSeedGenerator", feature = "Org+BouncyCastle+Crypto+Prng+ThreadedSeedGenerator")]
    class ThreadedSeedGenerator: __il::Il2CppObject {
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Prng+ThreadedSeedGenerator+SeedGenerator")]
            pub SeedGenerator = crate::Org::BouncyCastle::Crypto::Prng::ThreadedSeedGenerator_SeedGenerator;
        }
        methods {
            inst fn GenerateSeed(numBytes: i32, fast: bool) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+ThreadedSeedGenerator+SeedGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "ThreadedSeedGenerator/SeedGenerator", feature = "Org+BouncyCastle+Crypto+Prng+ThreadedSeedGenerator+SeedGenerator")]
    class ThreadedSeedGenerator_SeedGenerator: __il::Il2CppObject {
        fields {
            pub counter: i32,
            pub stop: bool,
        }
        methods {
            inst fn DoGenerateSeed(numBytes: i32, fast: bool) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GenerateSeed(numBytes: i32, fast: bool) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn Run(ignored: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
