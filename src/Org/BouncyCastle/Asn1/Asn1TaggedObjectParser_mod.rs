use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1TaggedObjectParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1TaggedObjectParser", feature = "Org+BouncyCastle+Asn1+Asn1TaggedObjectParser")]
    interface Asn1TaggedObjectParser, contract = Asn1TaggedObjectParser_Methods {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        methods {
            virtual(1) fn GetObjectParser(tag: i32, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
            virtual(0) fn get_TagNo() -> i32;
        }
    }
}
