use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+BufferedBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "BufferedBlockCipher", feature = "Org+BouncyCastle+Crypto+BufferedBlockCipher")]
    class BufferedBlockCipher: crate::Org::BouncyCastle::Crypto::BufferedCipherBase {
        fields {
            pub buf: __il::Gc<__il::Il2CppArray<u8>>,
            pub bufOff: i32,
            pub forEncryption: bool,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
        }
        methods {
            virtual(33) fn DoFinal_0() -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            virtual(36) fn DoFinal_Il2CppArray_i32_2(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "DoFinal";
            virtual(35) fn DoFinal_Il2CppArray_i32_i32_1(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            virtual(24) fn GetBlockSize() -> i32;
            virtual(25) fn GetOutputSize(length: i32) -> i32;
            virtual(26) fn GetUpdateOutputSize(length: i32) -> i32;
            virtual(23) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_0();
            ctor fn New_IBlockCipher1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>);
            virtual(28) fn ProcessByte_Il2CppArray_i32_0(input: u8, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "ProcessByte";
            virtual(27) fn ProcessByte_u8_1(input: u8) -> __il::Gc<__il::Il2CppArray<u8>> = "ProcessByte";
            virtual(32) fn ProcessBytes_Il2CppArray_i32_1(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "ProcessBytes";
            virtual(30) fn ProcessBytes_Il2CppArray_i32_i32_0(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "ProcessBytes";
            virtual(39) fn Reset();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IBlockCipher1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) = ".ctor";
            virtual(22) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
