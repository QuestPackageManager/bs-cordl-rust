use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+CertifiedKeyPair")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "CertifiedKeyPair", feature = "Org+BouncyCastle+Asn1+Cmp+CertifiedKeyPair")]
    class CertifiedKeyPair: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certOrEncCert: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertOrEncCert>,
            pub privateKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>,
            pub publicationInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PkiPublicationInfo>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertifiedKeyPair>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_CertOrEncCert1(certOrEncCert: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertOrEncCert>);
            ctor fn New_CertOrEncCert_EncryptedValue_PkiPublicationInfo2(certOrEncCert: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertOrEncCert>, privateKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>, publicationInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PkiPublicationInfo>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_CertOrEncCert1(certOrEncCert: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertOrEncCert>) = ".ctor";
            inst fn _ctor_CertOrEncCert_EncryptedValue_PkiPublicationInfo2(certOrEncCert: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertOrEncCert>, privateKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>, publicationInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PkiPublicationInfo>) = ".ctor";
            virtual(6) fn get_CertOrEncCert() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertOrEncCert>;
            virtual(7) fn get_PrivateKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>;
            virtual(8) fn get_PublicationInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PkiPublicationInfo>;
        }
    }
}
