use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1SequenceParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1SequenceParser", feature = "Org+BouncyCastle+Asn1+Asn1SequenceParser")]
    interface Asn1SequenceParser, contract = Asn1SequenceParser_Methods {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        methods {
            virtual(0) fn ReadObject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
        }
    }
}
