use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+ChaChaEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "ChaChaEngine", feature = "Org+BouncyCastle+Crypto+Engines+ChaChaEngine")]
    class ChaChaEngine: crate::Org::BouncyCastle::Crypto::Engines::Salsa20Engine {
        methods {
            virtual(13) fn AdvanceCounter();
            static fn ChachaCore(rounds: i32, input: __il::Gc<__il::Il2CppArray<u32>>, x: __il::Gc<__il::Il2CppArray<u32>>);
            virtual(18) fn GenerateKeyStream(output: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_0();
            ctor fn New_i32_1(rounds: i32);
            virtual(16) fn ResetCounter();
            virtual(17) fn SetKey(keyBytes: __il::Gc<__il::Il2CppArray<u8>>, ivBytes: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(rounds: i32) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
