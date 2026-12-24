use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IStreamCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IStreamCipher", feature = "Org+BouncyCastle+Crypto+IStreamCipher")]
    interface IStreamCipher, contract = IStreamCipher_Methods {
        methods {
            virtual(1) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(3) fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            virtual(4) fn Reset();
            virtual(2) fn ReturnByte(input: u8) -> u8;
            virtual(0) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
