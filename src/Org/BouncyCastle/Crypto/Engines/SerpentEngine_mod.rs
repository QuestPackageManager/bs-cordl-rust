use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+SerpentEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "SerpentEngine", feature = "Org+BouncyCastle+Crypto+Engines+SerpentEngine")]
    class SerpentEngine: crate::Org::BouncyCastle::Crypto::Engines::SerpentEngineBase {
        methods {
            virtual(17) fn DecryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(16) fn EncryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(15) fn MakeWorkingKey(key: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
