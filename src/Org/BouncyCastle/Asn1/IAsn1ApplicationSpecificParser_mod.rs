use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IAsn1ApplicationSpecificParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "IAsn1ApplicationSpecificParser", feature = "Org+BouncyCastle+Asn1+IAsn1ApplicationSpecificParser")]
    interface IAsn1ApplicationSpecificParser, contract = IAsn1ApplicationSpecificParser_Methods {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        methods {
            virtual(0) fn ReadObject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
        }
    }
}
