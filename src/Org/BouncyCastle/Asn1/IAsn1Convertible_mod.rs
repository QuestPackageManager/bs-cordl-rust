use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IAsn1Convertible")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "IAsn1Convertible", feature = "Org+BouncyCastle+Asn1+IAsn1Convertible")]
    interface IAsn1Convertible, contract = IAsn1Convertible_Methods {
        methods {
            virtual(0) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
        }
    }
}
