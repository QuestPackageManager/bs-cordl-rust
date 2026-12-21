use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Internal+Cryptography+Pal+CertificateData")]
cordl_type! {
    #[il2cpp("Internal.Cryptography.Pal", "CertificateData", feature = "Internal+Cryptography+Pal+CertificateData")]
    struct CertificateData {
        fields {
            pub RawData: __il::Gc<__il::Il2CppArray<u8>>,
            pub SubjectPublicKeyInfo: __il::Gc<__il::Il2CppArray<u8>>,
            pub Version: i32,
            pub SerialNumber: __il::Gc<__il::Il2CppArray<u8>>,
            pub TbsSignature: crate::Internal::Cryptography::Pal::CertificateData_AlgorithmIdentifier,
            pub Issuer: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>,
            pub NotBefore: crate::System::DateTime,
            pub NotAfter: crate::System::DateTime,
            pub Subject: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>,
            pub PublicKeyAlgorithm: crate::Internal::Cryptography::Pal::CertificateData_AlgorithmIdentifier,
            pub PublicKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub IssuerUniqueId: __il::Gc<__il::Il2CppArray<u8>>,
            pub SubjectUniqueId: __il::Gc<__il::Il2CppArray<u8>>,
            pub Extensions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Extension>>>,
            pub SignatureAlgorithm: crate::Internal::Cryptography::Pal::CertificateData_AlgorithmIdentifier,
            pub SignatureValue: __il::Gc<__il::Il2CppArray<u8>>,
        }
        types {
            #[cfg(feature = "Internal+Cryptography+Pal+CertificateData+AlgorithmIdentifier")]
            pub AlgorithmIdentifier = crate::Internal::Cryptography::Pal::CertificateData_AlgorithmIdentifier;
        }
        methods {
            static fn FindAltNameMatch(extensionBytes: __il::Gc<__il::Il2CppArray<u8>>, matchType: crate::Internal::Cryptography::Pal::GeneralNameType, otherOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetNameInfo(nameType: crate::System::Security::Cryptography::X509Certificates::X509NameType, forIssuer: bool) -> __il::Gc<__il::Il2CppString>;
            static fn GetSimpleNameInfo(name: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>) -> __il::Gc<__il::Il2CppString>;
            static fn ReadReverseRdns(name: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>>;
            inst fn _ctor(rawData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Internal+Cryptography+Pal+CertificateData+AlgorithmIdentifier")]
cordl_type! {
    #[il2cpp("Internal.Cryptography.Pal", "CertificateData/AlgorithmIdentifier", feature = "Internal+Cryptography+Pal+CertificateData+AlgorithmIdentifier")]
    struct CertificateData_AlgorithmIdentifier {
        fields {
            pub AlgorithmId: __il::Gc<__il::Il2CppString>,
            pub Parameters: __il::Gc<__il::Il2CppArray<u8>>,
        }
    }
}
