use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+ConstructedOctetStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "ConstructedOctetStream", feature = "Org+BouncyCastle+Asn1+ConstructedOctetStream")]
    class ConstructedOctetStream: crate::Org::BouncyCastle::Utilities::IO::BaseInputStream {
        fields {
            pub _parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>,
            pub _first: bool,
            pub _currentStream: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            inst fn GetNextParser() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetStringParser>;
            ctor fn New(parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            inst fn _ctor(parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>) = ".ctor";
        }
    }
}
