use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+CertTemplate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "CertTemplate", feature = "Org+BouncyCastle+Asn1+Crmf+CertTemplate")]
    class CertTemplate: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub signingAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub validity: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::OptionalValidity>,
            pub subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub publicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>,
            pub issuerUID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
            pub subjectUID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
            pub extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            virtual(15) fn get_Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            virtual(9) fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            virtual(13) fn get_IssuerUID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            virtual(12) fn get_PublicKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>;
            virtual(7) fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            virtual(8) fn get_SigningAlg() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            virtual(11) fn get_Subject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            virtual(14) fn get_SubjectUID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            virtual(10) fn get_Validity() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::OptionalValidity>;
            virtual(6) fn get_Version() -> i32;
        }
    }
}
