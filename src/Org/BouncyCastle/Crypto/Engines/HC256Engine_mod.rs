use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+HC256Engine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "HC256Engine", feature = "Org+BouncyCastle+Crypto+Engines+HC256Engine")]
    class HC256Engine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IStreamCipher,
        }
        fields {
            pub p: __il::Gc<__il::Il2CppArray<u32>>,
            pub q: __il::Gc<__il::Il2CppArray<u32>>,
            pub cnt: u32,
            pub key: __il::Gc<__il::Il2CppArray<u8>>,
            pub iv: __il::Gc<__il::Il2CppArray<u8>>,
            pub initialised: bool,
            pub buf: __il::Gc<__il::Il2CppArray<u8>>,
            pub idx: i32,
        }
        methods {
            inst fn GetByte() -> u8;
            inst fn Init_0() = "Init";
            virtual(10) fn Init__cordl_bool_ICipherParameters1(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) = "Init";
            ctor fn New();
            virtual(11) fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(12) fn Reset();
            virtual(13) fn ReturnByte(input: u8) -> u8;
            static fn RotateRight(x: u32, bits: i32) -> u32;
            inst fn Step() -> u32;
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
