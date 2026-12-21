use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerApplicationSpecificParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerApplicationSpecificParser", feature = "Org+BouncyCastle+Asn1+BerApplicationSpecificParser")]
    class BerApplicationSpecificParser: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1ApplicationSpecificParser,
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        fields {
            pub tag: i32,
            pub parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>,
        }
        methods {
            ctor fn New(tag: i32, parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>);
            inst fn ReadObject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
            inst fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(tag: i32, parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>) = ".ctor";
        }
    }
}
