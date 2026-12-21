use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerExternalParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerExternalParser", feature = "Org+BouncyCastle+Asn1+DerExternalParser")]
    class DerExternalParser: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub _parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>,
        }
        methods {
            ctor fn New(parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>);
            inst fn ReadObject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>) = ".ctor";
        }
    }
}
