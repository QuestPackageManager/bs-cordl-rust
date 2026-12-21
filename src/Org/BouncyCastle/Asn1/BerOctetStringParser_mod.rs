use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerOctetStringParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerOctetStringParser", feature = "Org+BouncyCastle+Asn1+BerOctetStringParser")]
    class BerOctetStringParser: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Asn1::Asn1OctetStringParser,
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        fields {
            pub _parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>,
        }
        methods {
            inst fn GetOctetStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New(parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>);
            inst fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>) = ".ctor";
        }
    }
}
