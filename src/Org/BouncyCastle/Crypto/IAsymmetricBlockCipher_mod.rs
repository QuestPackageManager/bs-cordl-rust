use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IAsymmetricBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IAsymmetricBlockCipher", feature = "Org+BouncyCastle+Crypto+IAsymmetricBlockCipher")]
    interface IAsymmetricBlockCipher, contract = IAsymmetricBlockCipher_Methods {
        methods {
            virtual(2) fn GetInputBlockSize() -> i32;
            virtual(3) fn GetOutputBlockSize() -> i32;
            virtual(1) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(4) fn ProcessBlock(inBuf: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(0) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
