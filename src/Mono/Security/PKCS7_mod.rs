use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+PKCS7")]
cordl_type! {
    #[il2cpp("Mono.Security", "PKCS7", feature = "Mono+Security+PKCS7")]
    class PKCS7: __il::Il2CppObject {
        types {
            #[cfg(feature = "Mono+Security+PKCS7+ContentInfo")]
            pub ContentInfo = crate::Mono::Security::PKCS7_ContentInfo;
            #[cfg(feature = "Mono+Security+PKCS7+EncryptedData")]
            pub EncryptedData = crate::Mono::Security::PKCS7_EncryptedData;
            #[cfg(feature = "Mono+Security+PKCS7+SignedData")]
            pub SignedData = crate::Mono::Security::PKCS7_SignedData;
            #[cfg(feature = "Mono+Security+PKCS7+SignerInfo")]
            pub SignerInfo = crate::Mono::Security::PKCS7_SignerInfo;
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Security+PKCS7+ContentInfo")]
cordl_type! {
    #[il2cpp("Mono.Security", "PKCS7/ContentInfo", feature = "Mono+Security+PKCS7+ContentInfo")]
    class PKCS7_ContentInfo: __il::Il2CppObject {
        fields {
            pub contentType: __il::Gc<__il::Il2CppString>,
            pub content: __il::Gc<crate::Mono::Security::ASN1>,
        }
        methods {
            inst fn GetASN1() -> __il::Gc<crate::Mono::Security::ASN1>;
            ctor fn New_0();
            ctor fn New_ASN1_3(asn1: __il::Gc<crate::Mono::Security::ASN1>);
            ctor fn New_Il2CppArray2(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString1(oid: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ASN1_3(asn1: __il::Gc<crate::Mono::Security::ASN1>) = ".ctor";
            inst fn _ctor_Il2CppArray2(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString1(oid: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_ASN1() -> __il::Gc<crate::Mono::Security::ASN1>;
            inst fn get_Content() -> __il::Gc<crate::Mono::Security::ASN1>;
            inst fn get_ContentType() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Content(value: __il::Gc<crate::Mono::Security::ASN1>);
            inst fn set_ContentType(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Security+PKCS7+EncryptedData")]
cordl_type! {
    #[il2cpp("Mono.Security", "PKCS7/EncryptedData", feature = "Mono+Security+PKCS7+EncryptedData")]
    class PKCS7_EncryptedData: __il::Il2CppObject {
        fields {
            pub _version: u8,
            pub _content: __il::Gc<crate::Mono::Security::PKCS7_ContentInfo>,
            pub _encryptionAlgorithm: __il::Gc<crate::Mono::Security::PKCS7_ContentInfo>,
            pub _encrypted: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_ASN1_1(asn1: __il::Gc<crate::Mono::Security::ASN1>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ASN1_1(asn1: __il::Gc<crate::Mono::Security::ASN1>) = ".ctor";
            inst fn get_EncryptedContent() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_EncryptionAlgorithm() -> __il::Gc<crate::Mono::Security::PKCS7_ContentInfo>;
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Security+PKCS7+SignedData")]
cordl_type! {
    #[il2cpp("Mono.Security", "PKCS7/SignedData", feature = "Mono+Security+PKCS7+SignedData")]
    class PKCS7_SignedData: __il::Il2CppObject {
        fields {
            pub version: u8,
            pub hashAlgorithm: __il::Gc<__il::Il2CppString>,
            pub contentInfo: __il::Gc<crate::Mono::Security::PKCS7_ContentInfo>,
            pub certs: __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>,
            pub crls: __il::Gc<crate::System::Collections::ArrayList>,
            pub signerInfo: __il::Gc<crate::Mono::Security::PKCS7_SignerInfo>,
            pub mda: bool,
        }
        methods {
            ctor fn New(asn1: __il::Gc<crate::Mono::Security::ASN1>);
            inst fn OidToName(oid: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(asn1: __il::Gc<crate::Mono::Security::ASN1>) = ".ctor";
            inst fn get_Certificates() -> __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>;
            inst fn get_ContentInfo() -> __il::Gc<crate::Mono::Security::PKCS7_ContentInfo>;
            inst fn get_SignerInfo() -> __il::Gc<crate::Mono::Security::PKCS7_SignerInfo>;
            inst fn set_HashName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_Mono+Security+PKCS7+SignerInfo")]
cordl_type! {
    #[il2cpp("Mono.Security", "PKCS7/SignerInfo", feature = "Mono+Security+PKCS7+SignerInfo")]
    class PKCS7_SignerInfo: __il::Il2CppObject {
        fields {
            pub version: u8,
            pub hashAlgorithm: __il::Gc<__il::Il2CppString>,
            pub authenticatedAttributes: __il::Gc<crate::System::Collections::ArrayList>,
            pub unauthenticatedAttributes: __il::Gc<crate::System::Collections::ArrayList>,
            pub signature: __il::Gc<__il::Il2CppArray<u8>>,
            pub issuer: __il::Gc<__il::Il2CppString>,
            pub serial: __il::Gc<__il::Il2CppArray<u8>>,
            pub ski: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_ASN1_1(asn1: __il::Gc<crate::Mono::Security::ASN1>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ASN1_1(asn1: __il::Gc<crate::Mono::Security::ASN1>) = ".ctor";
            inst fn get_AuthenticatedAttributes() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_HashName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IssuerName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SerialNumber() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_Signature() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_UnauthenticatedAttributes() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_Version() -> u8;
            inst fn set_HashName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
