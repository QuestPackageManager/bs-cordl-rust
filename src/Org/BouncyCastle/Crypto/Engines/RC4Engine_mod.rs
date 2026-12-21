use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+RC4Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "RC4Engine", feature = "Org+BouncyCastle+Crypto+Engines+RC4Engine")]
    class RC4Engine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IStreamCipher,
        }
        fields {
            pub engineState: __il::Gc<__il::Il2CppArray<u8>>,
            pub x: i32,
            pub y: i32,
            pub workingKey: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(9) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(12) fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(13) fn Reset();
            virtual(11) fn ReturnByte(input: u8) -> u8;
            inst fn SetKey(keyBytes: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor() = ".ctor";
            virtual(10) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
