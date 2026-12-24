use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+IAeadCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "IAeadCipher", feature = "Org+BouncyCastle+Crypto+Modes+IAeadCipher")]
    interface IAeadCipher, contract = IAeadCipher_Methods {
        methods {
            virtual(6) fn DoFinal(outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(7) fn GetMac() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(9) fn GetOutputSize(len: i32) -> i32;
            virtual(8) fn GetUpdateOutputSize(len: i32) -> i32;
            virtual(1) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(2) fn ProcessAadByte(input: u8);
            virtual(3) fn ProcessAadBytes(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            virtual(4) fn ProcessByte(input: u8, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(5) fn ProcessBytes(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(10) fn Reset();
            virtual(0) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
