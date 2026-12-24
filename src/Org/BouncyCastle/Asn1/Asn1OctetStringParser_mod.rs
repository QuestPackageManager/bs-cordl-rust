use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1OctetStringParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1OctetStringParser", feature = "Org+BouncyCastle+Asn1+Asn1OctetStringParser")]
    interface Asn1OctetStringParser, contract = Asn1OctetStringParser_Methods {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        methods {
            virtual(0) fn GetOctetStream() -> __il::Gc<crate::System::IO::Stream>;
        }
    }
}
