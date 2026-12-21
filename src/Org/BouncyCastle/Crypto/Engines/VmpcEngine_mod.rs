use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+VmpcEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "VmpcEngine", feature = "Org+BouncyCastle+Crypto+Engines+VmpcEngine")]
    class VmpcEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IStreamCipher,
        }
        fields {
            pub n: u8,
            pub P: __il::Gc<__il::Il2CppArray<u8>>,
            pub s: u8,
            pub workingIV: __il::Gc<__il::Il2CppArray<u8>>,
            pub workingKey: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(11) fn InitKey(keyBytes: __il::Gc<__il::Il2CppArray<u8>>, ivBytes: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New();
            virtual(12) fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(13) fn Reset();
            virtual(14) fn ReturnByte(input: u8) -> u8;
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
