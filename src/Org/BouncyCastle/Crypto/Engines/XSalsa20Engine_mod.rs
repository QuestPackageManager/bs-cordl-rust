use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+XSalsa20Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "XSalsa20Engine", feature = "Org+BouncyCastle+Crypto+Engines+XSalsa20Engine")]
    class XSalsa20Engine: crate::Org::BouncyCastle::Crypto::Engines::Salsa20Engine {
        methods {
            ctor fn New();
            virtual(17) fn SetKey(keyBytes: __il::Gc<__il::Il2CppArray<u8>>, ivBytes: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NonceSize() -> i32;
        }
    }
}
