use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+TbsCertificateList")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "TbsCertificateList", feature = "Org+BouncyCastle+Asn1+X509+TbsCertificateList")]
    class TbsCertificateList: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub signature: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub thisUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
            pub nextUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
            pub revokedCertificates: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub crlExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Asn1+X509+TbsCertificateList+RevokedCertificatesEnumeration")]
            pub RevokedCertificatesEnumeration = crate::Org::BouncyCastle::Asn1::X509::TbsCertificateList_RevokedCertificatesEnumeration;
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateList> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateList> = "GetInstance";
            inst fn GetRevokedCertificateEnumeration() -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn GetRevokedCertificates() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::CrlEntry>>>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_NextUpdate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>;
            inst fn get_Signature() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_ThisUpdate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>;
            inst fn get_Version() -> i32;
            inst fn get_VersionNumber() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+X509+TbsCertificateList+RevokedCertificatesEnumeration"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "TbsCertificateList/RevokedCertificatesEnumeration", feature = "Org+BouncyCastle+Asn1+X509+TbsCertificateList+RevokedCertificatesEnumeration")]
    class TbsCertificateList_RevokedCertificatesEnumeration: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub en: __il::Gc<crate::System::Collections::IEnumerable>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Asn1+X509+TbsCertificateList+RevokedCertificatesEnumeration+RevokedCertificatesEnumerator")]
            pub RevokedCertificatesEnumerator = crate::Org::BouncyCastle::Asn1::X509::TbsCertificateList_RevokedCertificatesEnumeration_RevokedCertificatesEnumerator;
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New(en: __il::Gc<crate::System::Collections::IEnumerable>);
            inst fn _ctor(en: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Asn1+X509+TbsCertificateList+RevokedCertificatesEnumeration+RevokedCertificatesEnumerator"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "TbsCertificateList/RevokedCertificatesEnumeration/RevokedCertificatesEnumerator", feature = "Org+BouncyCastle+Asn1+X509+TbsCertificateList+RevokedCertificatesEnumeration+RevokedCertificatesEnumerator")]
    class TbsCertificateList_RevokedCertificatesEnumeration_RevokedCertificatesEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub e: __il::Gc<crate::System::Collections::IEnumerator>,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(e: __il::Gc<crate::System::Collections::IEnumerator>);
            inst fn Reset();
            inst fn _ctor(e: __il::Gc<crate::System::Collections::IEnumerator>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
