use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+BufferedCipherBase")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "BufferedCipherBase", feature = "Org+BouncyCastle+Crypto+BufferedCipherBase")]
    class BufferedCipherBase: __il::Il2CppObject, contract = BufferedCipherBase_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::IBufferedCipher,
        }
        methods {
            abstract(33) fn DoFinal_0() -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            virtual(34) fn DoFinal_Il2CppArray1(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            virtual(37) fn DoFinal_Il2CppArray_Il2CppArray_i32_4(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "DoFinal";
            virtual(36) fn DoFinal_Il2CppArray_i32_3(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "DoFinal";
            abstract(35) fn DoFinal_Il2CppArray_i32_i32_2(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            virtual(38) fn DoFinal_Il2CppArray_i32_i32_Il2CppArray_i32_5(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "DoFinal";
            abstract(24) fn GetBlockSize() -> i32;
            abstract(25) fn GetOutputSize(inputLen: i32) -> i32;
            abstract(26) fn GetUpdateOutputSize(inputLen: i32) -> i32;
            abstract(23) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(28) fn ProcessByte_Il2CppArray_i32_1(input: u8, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "ProcessByte";
            abstract(27) fn ProcessByte_u8_0(input: u8) -> __il::Gc<__il::Il2CppArray<u8>> = "ProcessByte";
            virtual(29) fn ProcessBytes_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "ProcessBytes";
            virtual(31) fn ProcessBytes_Il2CppArray_i32_2(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "ProcessBytes";
            abstract(30) fn ProcessBytes_i32_i32_1(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "ProcessBytes";
            virtual(32) fn ProcessBytes_i32_i32_Il2CppArray_i32_3(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "ProcessBytes";
            abstract(39) fn Reset();
            inst fn _ctor() = ".ctor";
            abstract(22) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
