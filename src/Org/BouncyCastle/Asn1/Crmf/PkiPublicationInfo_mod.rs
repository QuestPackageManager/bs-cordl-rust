use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+PkiPublicationInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "PkiPublicationInfo", feature = "Org+BouncyCastle+Asn1+Crmf+PkiPublicationInfo")]
    class PkiPublicationInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub action: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub pubInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PkiPublicationInfo>;
            virtual(7) fn GetPubInfos() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::SinglePubInfo>>>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            virtual(6) fn get_Action() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
