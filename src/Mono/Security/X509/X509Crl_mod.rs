use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+X509Crl")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X509Crl", feature = "Mono+Security+X509+X509Crl")]
    class X509Crl: __il::Il2CppObject {
        fields {
            pub issuer: __il::Gc<__il::Il2CppString>,
            pub version: u8,
            pub thisUpdate: crate::System::DateTime,
            pub nextUpdate: crate::System::DateTime,
            pub entries: __il::Gc<crate::System::Collections::ArrayList>,
            pub signatureOID: __il::Gc<__il::Il2CppString>,
            pub signature: __il::Gc<__il::Il2CppArray<u8>>,
            pub extensions: __il::Gc<crate::Mono::Security::X509::X509ExtensionCollection>,
            pub encoded: __il::Gc<__il::Il2CppArray<u8>>,
            pub hash_value: __il::Gc<__il::Il2CppArray<u8>>,
        }
        types {
            #[cfg(feature = "Mono+Security+X509+X509Crl+X509CrlEntry")]
            pub X509CrlEntry = crate::Mono::Security::X509::X509Crl_X509CrlEntry;
        }
        methods {
            inst fn Compare(array1: __il::Gc<__il::Il2CppArray<u8>>, array2: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn GetCrlEntry_Il2CppArray1(serialNumber: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Mono::Security::X509::X509Crl_X509CrlEntry> = "GetCrlEntry";
            inst fn GetCrlEntry_X509Certificate0(x509: __il::Gc<crate::Mono::Security::X509::X509Certificate>) -> __il::Gc<crate::Mono::Security::X509::X509Crl_X509CrlEntry> = "GetCrlEntry";
            ctor fn New(crl: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Parse(crl: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn VerifySignature_AsymmetricAlgorithm2(aa: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>) -> bool = "VerifySignature";
            inst fn VerifySignature_DSA0(dsa: __il::Gc<crate::System::Security::Cryptography::DSA>) -> bool = "VerifySignature";
            inst fn VerifySignature_RSA1(rsa: __il::Gc<crate::System::Security::Cryptography::RSA>) -> bool = "VerifySignature";
            inst fn _ctor(crl: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Extensions() -> __il::Gc<crate::Mono::Security::X509::X509ExtensionCollection>;
            inst fn get_Hash() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_IssuerName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NextUpdate() -> crate::System::DateTime;
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Security+X509+X509Crl+X509CrlEntry")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X509Crl/X509CrlEntry", feature = "Mono+Security+X509+X509Crl+X509CrlEntry")]
    class X509Crl_X509CrlEntry: __il::Il2CppObject {
        fields {
            pub sn: __il::Gc<__il::Il2CppArray<u8>>,
            pub revocationDate: crate::System::DateTime,
            pub extensions: __il::Gc<crate::Mono::Security::X509::X509ExtensionCollection>,
        }
        methods {
            ctor fn New(entry: __il::Gc<crate::Mono::Security::ASN1>);
            inst fn _ctor(entry: __il::Gc<crate::Mono::Security::ASN1>) = ".ctor";
            inst fn get_Extensions() -> __il::Gc<crate::Mono::Security::X509::X509ExtensionCollection>;
            inst fn get_RevocationDate() -> crate::System::DateTime;
            inst fn get_SerialNumber() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
