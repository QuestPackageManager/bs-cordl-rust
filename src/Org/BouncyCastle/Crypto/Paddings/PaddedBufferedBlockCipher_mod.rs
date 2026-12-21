use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Paddings+PaddedBufferedBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Paddings", "PaddedBufferedBlockCipher", feature = "Org+BouncyCastle+Crypto+Paddings+PaddedBufferedBlockCipher")]
    class PaddedBufferedBlockCipher: crate::Org::BouncyCastle::Crypto::BufferedBlockCipher {
        fields {
            pub padding: __il::Gc<crate::Org::BouncyCastle::Crypto::Paddings::IBlockCipherPadding>,
        }
        methods {
            virtual(36) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(25) fn GetOutputSize(length: i32) -> i32;
            virtual(26) fn GetUpdateOutputSize(length: i32) -> i32;
            virtual(23) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_IBlockCipher1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            ctor fn New_IBlockCipherPadding0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, padding: __il::Gc<crate::Org::BouncyCastle::Crypto::Paddings::IBlockCipherPadding>);
            virtual(28) fn ProcessByte(input: u8, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(32) fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn _ctor_IBlockCipher1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            inst fn _ctor_IBlockCipherPadding0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, padding: __il::Gc<crate::Org::BouncyCastle::Crypto::Paddings::IBlockCipherPadding>) = ".ctor";
        }
    }
}
