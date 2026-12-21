use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+SinglePubInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "SinglePubInfo", feature = "Org+BouncyCastle+Asn1+Crmf+SinglePubInfo")]
    class SinglePubInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub pubMethod: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub pubLocation: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::SinglePubInfo>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            virtual(6) fn get_PubLocation() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
        }
    }
}
