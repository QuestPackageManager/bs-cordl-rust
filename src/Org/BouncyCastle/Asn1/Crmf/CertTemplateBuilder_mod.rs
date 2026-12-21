use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+CertTemplateBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "CertTemplateBuilder", feature = "Org+BouncyCastle+Asn1+Crmf+CertTemplateBuilder")]
    class CertTemplateBuilder: __il::Il2CppObject {
        fields {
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
            inst fn AddOptional(v: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>, tagNo: i32, isExplicit: bool, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(14) fn Build() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>;
            ctor fn New();
            virtual(13) fn SetExtensions(extens: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplateBuilder>;
            virtual(7) fn SetIssuer(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplateBuilder>;
            virtual(11) fn SetIssuerUID(uid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplateBuilder>;
            virtual(10) fn SetPublicKey(spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplateBuilder>;
            virtual(5) fn SetSerialNumber(ser: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplateBuilder>;
            virtual(6) fn SetSigningAlg(aid: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplateBuilder>;
            virtual(9) fn SetSubject(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplateBuilder>;
            virtual(12) fn SetSubjectUID(uid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplateBuilder>;
            virtual(8) fn SetValidity(v: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::OptionalValidity>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplateBuilder>;
            virtual(4) fn SetVersion(ver: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplateBuilder>;
            inst fn _ctor() = ".ctor";
        }
    }
}
