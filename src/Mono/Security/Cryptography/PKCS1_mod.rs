use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+PKCS1")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "PKCS1", feature = "Mono+Security+Cryptography+PKCS1")]
    class PKCS1: __il::Il2CppObject {
        methods {
            static fn Compare(array1: __il::Gc<__il::Il2CppArray<u8>>, array2: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn CreateFromName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::Cryptography::HashAlgorithm>;
            static fn Encode_v15(hash: __il::Gc<crate::System::Security::Cryptography::HashAlgorithm>, hashValue: __il::Gc<__il::Il2CppArray<u8>>, emLength: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn I2OSP(x: __il::Gc<__il::Il2CppArray<u8>>, _cordl_size: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn OS2IP(x: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn RSAVP1(rsa: __il::Gc<crate::System::Security::Cryptography::RSA>, s: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Verify_v15_HashAlgorithm0(rsa: __il::Gc<crate::System::Security::Cryptography::RSA>, hash: __il::Gc<crate::System::Security::Cryptography::HashAlgorithm>, hashValue: __il::Gc<__il::Il2CppArray<u8>>, signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "Verify_v15";
            static fn Verify_v15_HashAlgorithm__cordl_bool2(rsa: __il::Gc<crate::System::Security::Cryptography::RSA>, hash: __il::Gc<crate::System::Security::Cryptography::HashAlgorithm>, hashValue: __il::Gc<__il::Il2CppArray<u8>>, signature: __il::Gc<__il::Il2CppArray<u8>>, tryNonStandardEncoding: bool) -> bool = "Verify_v15";
            static fn Verify_v15_Il2CppString1(rsa: __il::Gc<crate::System::Security::Cryptography::RSA>, hashName: __il::Gc<__il::Il2CppString>, hashValue: __il::Gc<__il::Il2CppArray<u8>>, signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool = "Verify_v15";
        }
    }
}
