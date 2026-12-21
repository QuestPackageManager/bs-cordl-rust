use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+CtsBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "CtsBlockCipher", feature = "Org+BouncyCastle+Crypto+Modes+CtsBlockCipher")]
    class CtsBlockCipher: crate::Org::BouncyCastle::Crypto::BufferedBlockCipher {
        fields {
            pub blockSize: i32,
        }
        methods {
            virtual(36) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(25) fn GetOutputSize(length: i32) -> i32;
            virtual(26) fn GetUpdateOutputSize(length: i32) -> i32;
            ctor fn New(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            virtual(28) fn ProcessByte(input: u8, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(32) fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn _ctor(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
        }
    }
}
