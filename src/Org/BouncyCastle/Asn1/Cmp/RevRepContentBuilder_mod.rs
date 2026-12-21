use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+RevRepContentBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "RevRepContentBuilder", feature = "Org+BouncyCastle+Asn1+Cmp+RevRepContentBuilder")]
    class RevRepContentBuilder: __il::Il2CppObject {
        fields {
            pub status: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>,
            pub revCerts: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>,
            pub crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>,
        }
        methods {
            virtual(6) fn AddCrl(crl: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::RevRepContentBuilder>;
            virtual(5) fn Add_CertId1(status: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>, certId: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertId>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::RevRepContentBuilder> = "Add";
            virtual(4) fn Add_PkiStatusInfo0(status: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::RevRepContentBuilder> = "Add";
            virtual(7) fn Build() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::RevRepContent>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
