use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerSetParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerSetParser", feature = "Org+BouncyCastle+Asn1+BerSetParser")]
    class BerSetParser: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Asn1::Asn1SetParser,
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
