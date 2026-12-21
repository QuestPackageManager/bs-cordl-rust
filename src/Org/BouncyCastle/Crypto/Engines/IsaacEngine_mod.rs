use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+IsaacEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "IsaacEngine", feature = "Org+BouncyCastle+Crypto+Engines+IsaacEngine")]
    class IsaacEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IStreamCipher,
        }
        fields {
            pub engineState: __il::Gc<__il::Il2CppArray<u32>>,
            pub results: __il::Gc<__il::Il2CppArray<u32>>,
            pub a: u32,
            pub b: u32,
            pub c: u32,
            pub index: i32,
            pub keyStream: __il::Gc<__il::Il2CppArray<u8>>,
            pub workingKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub initialised: bool,
        }
        methods {
            virtual(9) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(11) fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(13) fn Reset();
            virtual(10) fn ReturnByte(input: u8) -> u8;
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn isaac();
            inst fn mix(x: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn setKey(keyBytes: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
