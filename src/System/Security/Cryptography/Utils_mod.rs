use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+Utils")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "Utils", feature = "System+Security+Cryptography+Utils")]
    class Utils: __il::Il2CppObject {
        methods {
            static fn ConvertByteArrayToInt(input: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            static fn ConvertIntToByteArray(dwInput: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn DWORDFromBigEndian(x: __il::Gc<__il::Il2CppObject>, digits: i32, block: __il::Gc<__il::Il2CppObject>);
            static fn DWORDFromLittleEndian(x: __il::Gc<__il::Il2CppObject>, digits: i32, block: __il::Gc<__il::Il2CppObject>);
            static fn DWORDToBigEndian(block: __il::Gc<__il::Il2CppArray<u8>>, x: __il::Gc<__il::Il2CppArray<u32>>, digits: i32);
            static fn DWORDToLittleEndian(block: __il::Gc<__il::Il2CppArray<u8>>, x: __il::Gc<__il::Il2CppArray<u32>>, digits: i32);
            static fn DiscardWhiteSpaces_Il2CppString0(inputBuffer: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "DiscardWhiteSpaces";
            static fn DiscardWhiteSpaces_i32_i32_1(inputBuffer: __il::Gc<__il::Il2CppString>, inputOffset: i32, inputCount: i32) -> __il::Gc<__il::Il2CppString> = "DiscardWhiteSpaces";
            static fn FixupKeyParity(key: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GenerateRandom(keySize: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn HasAlgorithm(dwCalg: i32, dwKeySize: i32) -> bool;
            static fn QuadWordFromBigEndian(x: __il::Gc<__il::Il2CppObject>, digits: i32, block: __il::Gc<__il::Il2CppObject>);
            static fn QuadWordToBigEndian(block: __il::Gc<__il::Il2CppArray<u8>>, x: __il::Gc<__il::Il2CppArray<u64>>, digits: i32);
            static fn _ProduceLegacyHmacValues() -> bool;
            static fn get_StaticRandomNumberGenerator() -> __il::Gc<crate::System::Security::Cryptography::RNGCryptoServiceProvider>;
        }
    }
}
