use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+BufferedIesCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "BufferedIesCipher", feature = "Org+BouncyCastle+Crypto+BufferedIesCipher")]
    class BufferedIesCipher: crate::Org::BouncyCastle::Crypto::BufferedCipherBase {
        fields {
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Engines::IesEngine>,
            pub forEncryption: bool,
            pub buffer: __il::Gc<crate::System::IO::MemoryStream>,
        }
        methods {
            virtual(33) fn DoFinal_0() -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            virtual(35) fn DoFinal_Il2CppArray_i32_i32_1(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            virtual(24) fn GetBlockSize() -> i32;
            virtual(25) fn GetOutputSize(inputLen: i32) -> i32;
            virtual(26) fn GetUpdateOutputSize(inputLen: i32) -> i32;
            virtual(23) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Engines::IesEngine>);
            virtual(27) fn ProcessByte(input: u8) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(30) fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(39) fn Reset();
            inst fn _ctor(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Engines::IesEngine>) = ".ctor";
            virtual(22) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
