use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+PKCS12")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "PKCS12", feature = "Mono+Security+X509+PKCS12")]
    class PKCS12: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _password: __il::Gc<__il::Il2CppArray<u8>>,
            pub _keyBags: __il::Gc<crate::System::Collections::ArrayList>,
            pub _secretBags: __il::Gc<crate::System::Collections::ArrayList>,
            pub _certs: __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>,
            pub _keyBagsChanged: bool,
            pub _secretBagsChanged: bool,
            pub _certsChanged: bool,
            pub _iterations: i32,
            pub _safeBags: __il::Gc<crate::System::Collections::ArrayList>,
            pub _rng: __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>,
        }
        types {
            #[cfg(feature = "Mono+Security+X509+PKCS12+DeriveBytes")]
            pub DeriveBytes = crate::Mono::Security::X509::PKCS12_DeriveBytes;
        }
        methods {
            inst fn AddCertificate_IDictionary1(cert: __il::Gc<crate::Mono::Security::X509::X509Certificate>, attributes: __il::Gc<crate::System::Collections::IDictionary>) = "AddCertificate";
            inst fn AddCertificate_X509Certificate0(cert: __il::Gc<crate::Mono::Security::X509::X509Certificate>) = "AddCertificate";
            inst fn AddPrivateKey(pki: __il::Gc<crate::Mono::Security::Cryptography::PKCS8_PrivateKeyInfo>);
            inst fn CertificateSafeBag(x509: __il::Gc<crate::Mono::Security::X509::X509Certificate>, attributes: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::Mono::Security::ASN1>;
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn Compare(expected: __il::Gc<__il::Il2CppArray<u8>>, actual: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn Decode(data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Decrypt_Il2CppString_Il2CppArray_i32_Il2CppArray0(algorithmOid: __il::Gc<__il::Il2CppString>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, encryptedData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Decrypt";
            inst fn Decrypt_PKCS7_EncryptedData1(ed: __il::Gc<crate::Mono::Security::PKCS7_EncryptedData>) -> __il::Gc<__il::Il2CppArray<u8>> = "Decrypt";
            inst fn Encrypt(algorithmOid: __il::Gc<__il::Il2CppString>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn EncryptedContentInfo(safeBags: __il::Gc<crate::Mono::Security::ASN1>, algorithmOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Mono::Security::PKCS7_ContentInfo>;
            virtual(1) fn Finalize();
            inst fn GetBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetExistingParameters(found: __il::ByRefMut<bool>) -> crate::System::Security::Cryptography::DSAParameters;
            inst fn GetSymmetricAlgorithm(algorithmOid: __il::Gc<__il::Il2CppString>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32) -> __il::Gc<crate::System::Security::Cryptography::SymmetricAlgorithm>;
            inst fn MAC(password: __il::Gc<__il::Il2CppArray<u8>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterations: i32, data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_0();
            ctor fn New_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_Il2CppString2(data: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppString>);
            inst fn ReadSafeBag(safeBag: __il::Gc<crate::Mono::Security::ASN1>);
            inst fn RemoveCertificate_IDictionary1(cert: __il::Gc<crate::Mono::Security::X509::X509Certificate>, attrs: __il::Gc<crate::System::Collections::IDictionary>) = "RemoveCertificate";
            inst fn RemoveCertificate_X509Certificate0(cert: __il::Gc<crate::Mono::Security::X509::X509Certificate>) = "RemoveCertificate";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppString2(data: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Certificates() -> __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>;
            inst fn get_IterationCount() -> i32;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::ArrayList>;
            static fn get_MaximumPasswordLength() -> i32;
            inst fn get_RNG() -> __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>;
            inst fn set_IterationCount(value: i32);
            inst fn set_Password(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Security+X509+PKCS12+DeriveBytes")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "PKCS12/DeriveBytes", feature = "Mono+Security+X509+PKCS12+DeriveBytes")]
    class PKCS12_DeriveBytes: __il::Il2CppObject {
        fields {
            pub _hashName: __il::Gc<__il::Il2CppString>,
            pub _iterations: i32,
            pub _password: __il::Gc<__il::Il2CppArray<u8>>,
            pub _salt: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Adjust(a: __il::Gc<__il::Il2CppArray<u8>>, aOff: i32, b: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Derive(diversifier: __il::Gc<__il::Il2CppArray<u8>>, n: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn DeriveIV(_cordl_size: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn DeriveKey(_cordl_size: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn DeriveMAC(_cordl_size: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_HashName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_IterationCount(value: i32);
            inst fn set_Password(value: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn set_Salt(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
