use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+EntropyUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "EntropyUtilities", feature = "Org+BouncyCastle+Crypto+Prng+EntropyUtilities")]
    class EntropyUtilities: __il::Il2CppObject, contract = EntropyUtilities_Methods {
        methods {
            static fn GenerateSeed(entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>, numBytes: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
