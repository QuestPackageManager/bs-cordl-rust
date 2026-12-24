use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1SetParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1SetParser", feature = "Org+BouncyCastle+Asn1+Asn1SetParser")]
    interface Asn1SetParser, contract = Asn1SetParser_Methods {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        methods {
            virtual(0) fn ReadObject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
        }
    }
}
