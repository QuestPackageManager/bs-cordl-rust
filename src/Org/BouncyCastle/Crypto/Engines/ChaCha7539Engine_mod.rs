use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+ChaCha7539Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "ChaCha7539Engine", feature = "Org+BouncyCastle+Crypto+Engines+ChaCha7539Engine")]
    class ChaCha7539Engine: crate::Org::BouncyCastle::Crypto::Engines::Salsa20Engine {
        methods {
            virtual(13) fn AdvanceCounter();
            virtual(18) fn GenerateKeyStream(output: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New();
            virtual(16) fn ResetCounter();
            virtual(17) fn SetKey(keyBytes: __il::Gc<__il::Il2CppArray<u8>>, ivBytes: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NonceSize() -> i32;
        }
    }
}
