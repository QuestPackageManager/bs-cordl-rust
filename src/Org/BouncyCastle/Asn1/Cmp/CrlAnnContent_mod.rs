use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+CrlAnnContent")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "CrlAnnContent", feature = "Org+BouncyCastle+Asn1+Cmp+CrlAnnContent")]
    class CrlAnnContent: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CrlAnnContent>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(6) fn ToCertificateListArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList>>>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
        }
    }
}
