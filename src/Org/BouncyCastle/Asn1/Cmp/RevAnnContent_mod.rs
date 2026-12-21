use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+RevAnnContent")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "RevAnnContent", feature = "Org+BouncyCastle+Asn1+Cmp+RevAnnContent")]
    class RevAnnContent: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub status: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusEncodable>,
            pub certId: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertId>,
            pub willBeRevokedAt: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub badSinceDate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub crlDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::RevAnnContent>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            virtual(9) fn get_BadSinceDate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
            virtual(7) fn get_CertID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertId>;
            virtual(10) fn get_CrlDetails() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            virtual(6) fn get_Status() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusEncodable>;
            virtual(8) fn get_WillBeRevokedAt() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
        }
    }
}
