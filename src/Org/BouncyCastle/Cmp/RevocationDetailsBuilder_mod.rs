use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cmp+RevocationDetailsBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cmp", "RevocationDetailsBuilder", feature = "Org+BouncyCastle+Cmp+RevocationDetailsBuilder")]
    class RevocationDetailsBuilder: __il::Il2CppObject {
        fields {
            pub _templateBuilder: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplateBuilder>,
        }
        methods {
            inst fn Build() -> __il::Gc<crate::Org::BouncyCastle::Cmp::RevocationDetails>;
            ctor fn New();
            inst fn SetIssuer(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::RevocationDetailsBuilder>;
            inst fn SetPublicKey(publicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::RevocationDetailsBuilder>;
            inst fn SetSerialNumber(serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::RevocationDetailsBuilder>;
            inst fn SetSubject(subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::RevocationDetailsBuilder>;
            inst fn _ctor() = ".ctor";
        }
    }
}
