use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerSequenceParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerSequenceParser", feature = "Org+BouncyCastle+Asn1+DerSequenceParser")]
    class DerSequenceParser: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Asn1::Asn1SequenceParser,
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        fields {
            pub _parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>,
        }
        methods {
            ctor fn New(parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>);
            inst fn ReadObject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
            inst fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>) = ".ctor";
        }
    }
}
