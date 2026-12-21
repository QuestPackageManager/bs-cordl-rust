use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+RevRepContent")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "RevRepContent", feature = "Org+BouncyCastle+Asn1+Cmp+RevRepContent")]
    class RevRepContent: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub status: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub revCerts: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            virtual(8) fn GetCrls() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::RevRepContent>;
            virtual(7) fn GetRevCerts() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertId>>>;
            virtual(6) fn GetStatus() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>>>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
        }
    }
}
