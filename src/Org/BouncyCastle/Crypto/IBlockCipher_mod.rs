use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IBlockCipher", feature = "Org+BouncyCastle+Crypto+IBlockCipher")]
    interface IBlockCipher, contract = IBlockCipher_Methods {
        methods {
            virtual(2) fn GetBlockSize() -> i32;
            virtual(1) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(4) fn ProcessBlock(inBuf: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outBuf: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(5) fn Reset();
            virtual(0) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn get_IsPartialBlockOkay() -> bool;
        }
    }
}
