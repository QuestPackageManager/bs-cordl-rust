use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+CertificationRequestInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "CertificationRequestInfo", feature = "Org+BouncyCastle+Asn1+Pkcs+CertificationRequestInfo")]
    class CertificationRequestInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub subjectPKInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>,
            pub attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::CertificationRequestInfo>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_X509Name_SubjectPublicKeyInfo_Asn1Set0(subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, pkInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            static fn ValidateAttributes(attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_X509Name_SubjectPublicKeyInfo_Asn1Set0(subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, pkInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn get_Attributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_Subject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_SubjectPublicKeyInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
