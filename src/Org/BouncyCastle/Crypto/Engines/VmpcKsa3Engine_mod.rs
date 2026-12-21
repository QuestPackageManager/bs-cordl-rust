use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+VmpcKsa3Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "VmpcKsa3Engine", feature = "Org+BouncyCastle+Crypto+Engines+VmpcKsa3Engine")]
    class VmpcKsa3Engine: crate::Org::BouncyCastle::Crypto::Engines::VmpcEngine {
        methods {
            virtual(11) fn InitKey(keyBytes: __il::Gc<__il::Il2CppArray<u8>>, ivBytes: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
