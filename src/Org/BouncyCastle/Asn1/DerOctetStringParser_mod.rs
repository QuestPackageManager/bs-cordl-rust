use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerOctetStringParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerOctetStringParser", feature = "Org+BouncyCastle+Asn1+DerOctetStringParser")]
    class DerOctetStringParser: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Asn1::Asn1OctetStringParser,
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        fields {
            pub stream: __il::Gc<crate::Org::BouncyCastle::Asn1::DefiniteLengthInputStream>,
        }
        methods {
            inst fn GetOctetStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New(stream: __il::Gc<crate::Org::BouncyCastle::Asn1::DefiniteLengthInputStream>);
            inst fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(stream: __il::Gc<crate::Org::BouncyCastle::Asn1::DefiniteLengthInputStream>) = ".ctor";
        }
    }
}
