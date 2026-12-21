use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+CryptoConvert")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "CryptoConvert", feature = "Mono+Security+Cryptography+CryptoConvert")]
    class CryptoConvert: __il::Il2CppObject {
        methods {
            static fn FromCapiPrivateKeyBlob_Il2CppArray0(blob: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::RSA> = "FromCapiPrivateKeyBlob";
            static fn FromCapiPrivateKeyBlob_i32_1(blob: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> __il::Gc<crate::System::Security::Cryptography::RSA> = "FromCapiPrivateKeyBlob";
            static fn GetParametersFromCapiPrivateKeyBlob(blob: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> crate::System::Security::Cryptography::RSAParameters;
            static fn ToHex(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            static fn ToInt32LE(bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32;
            static fn ToUInt32LE(bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> u32;
            static fn Trim(array: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
