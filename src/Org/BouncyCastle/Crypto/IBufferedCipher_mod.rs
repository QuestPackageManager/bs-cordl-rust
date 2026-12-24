use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IBufferedCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IBufferedCipher", feature = "Org+BouncyCastle+Crypto+IBufferedCipher")]
    interface IBufferedCipher, contract = IBufferedCipher_Methods {
        methods {
            virtual(11) fn DoFinal_0() -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            virtual(12) fn DoFinal_Il2CppArray1(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            virtual(15) fn DoFinal_Il2CppArray_Il2CppArray_i32_4(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "DoFinal";
            virtual(14) fn DoFinal_Il2CppArray_i32_3(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "DoFinal";
            virtual(13) fn DoFinal_Il2CppArray_i32_i32_2(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            virtual(16) fn DoFinal_Il2CppArray_i32_i32_Il2CppArray_i32_5(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "DoFinal";
            virtual(2) fn GetBlockSize() -> i32;
            virtual(3) fn GetOutputSize(inputLen: i32) -> i32;
            virtual(4) fn GetUpdateOutputSize(inputLen: i32) -> i32;
            virtual(1) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(6) fn ProcessByte_Il2CppArray_i32_1(input: u8, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "ProcessByte";
            virtual(5) fn ProcessByte_u8_0(input: u8) -> __il::Gc<__il::Il2CppArray<u8>> = "ProcessByte";
            virtual(7) fn ProcessBytes_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "ProcessBytes";
            virtual(9) fn ProcessBytes_Il2CppArray_i32_2(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "ProcessBytes";
            virtual(8) fn ProcessBytes_i32_i32_1(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "ProcessBytes";
            virtual(10) fn ProcessBytes_i32_i32_Il2CppArray_i32_3(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "ProcessBytes";
            virtual(17) fn Reset();
            virtual(0) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
