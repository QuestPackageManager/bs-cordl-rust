use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+CrlEntry")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "CrlEntry", feature = "Org+BouncyCastle+Asn1+X509+CrlEntry")]
    class CrlEntry: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub userCertificate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub revocationDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
            pub crlEntryExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_RevocationDate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>;
            inst fn get_UserCertificate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
