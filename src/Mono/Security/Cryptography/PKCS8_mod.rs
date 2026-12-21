use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+PKCS8")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "PKCS8", feature = "Mono+Security+Cryptography+PKCS8")]
    class PKCS8: __il::Il2CppObject {
        types {
            #[cfg(feature = "Mono+Security+Cryptography+PKCS8+EncryptedPrivateKeyInfo")]
            pub EncryptedPrivateKeyInfo = crate::Mono::Security::Cryptography::PKCS8_EncryptedPrivateKeyInfo;
            #[cfg(feature = "Mono+Security+Cryptography+PKCS8+PrivateKeyInfo")]
            pub PrivateKeyInfo = crate::Mono::Security::Cryptography::PKCS8_PrivateKeyInfo;
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+PKCS8+EncryptedPrivateKeyInfo")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "PKCS8/EncryptedPrivateKeyInfo", feature = "Mono+Security+Cryptography+PKCS8+EncryptedPrivateKeyInfo")]
    class PKCS8_EncryptedPrivateKeyInfo: __il::Il2CppObject {
        fields {
            pub _algorithm: __il::Gc<__il::Il2CppString>,
            pub _salt: __il::Gc<__il::Il2CppArray<u8>>,
            pub _iterations: i32,
            pub _data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Decode(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_0();
            ctor fn New_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Algorithm() -> __il::Gc<__il::Il2CppString>;
            inst fn get_EncryptedData() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_IterationCount() -> i32;
            inst fn get_Salt() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+PKCS8+PrivateKeyInfo")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "PKCS8/PrivateKeyInfo", feature = "Mono+Security+Cryptography+PKCS8+PrivateKeyInfo")]
    class PKCS8_PrivateKeyInfo: __il::Il2CppObject {
        fields {
            pub _version: i32,
            pub _algorithm: __il::Gc<__il::Il2CppString>,
            pub _key: __il::Gc<__il::Il2CppArray<u8>>,
            pub _list: __il::Gc<crate::System::Collections::ArrayList>,
        }
        methods {
            inst fn Decode(data: __il::Gc<__il::Il2CppArray<u8>>);
            static fn DecodeDSA(privateKey: __il::Gc<__il::Il2CppArray<u8>>, dsaParameters: crate::System::Security::Cryptography::DSAParameters) -> __il::Gc<crate::System::Security::Cryptography::DSA>;
            static fn DecodeRSA(keypair: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Security::Cryptography::RSA>;
            static fn Encode_AsymmetricAlgorithm2(aa: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>) -> __il::Gc<__il::Il2CppArray<u8>> = "Encode";
            static fn Encode_DSA1(dsa: __il::Gc<crate::System::Security::Cryptography::DSA>) -> __il::Gc<__il::Il2CppArray<u8>> = "Encode";
            static fn Encode_RSA0(rsa: __il::Gc<crate::System::Security::Cryptography::RSA>) -> __il::Gc<__il::Il2CppArray<u8>> = "Encode";
            ctor fn New_0();
            ctor fn New_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>);
            static fn Normalize(bigInt: __il::Gc<__il::Il2CppArray<u8>>, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn RemoveLeadingZero(bigInt: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Algorithm() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PrivateKey() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
