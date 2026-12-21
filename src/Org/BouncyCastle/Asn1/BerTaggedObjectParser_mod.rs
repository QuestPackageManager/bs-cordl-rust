use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerTaggedObjectParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerTaggedObjectParser", feature = "Org+BouncyCastle+Asn1+BerTaggedObjectParser")]
    class BerTaggedObjectParser: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Asn1::Asn1TaggedObjectParser,
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        fields {
            pub _constructed: bool,
            pub _tagNumber: i32,
            pub _parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>,
        }
        methods {
            inst fn GetObjectParser(tag: i32, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
            ctor fn New__cordl_bool_Asn1StreamParser1(constructed: bool, tagNumber: i32, parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>);
            ctor fn New_i32_Stream0(baseTag: i32, tagNumber: i32, contentStream: __il::Gc<crate::System::IO::Stream>);
            inst fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor__cordl_bool_Asn1StreamParser1(constructed: bool, tagNumber: i32, parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1StreamParser>) = ".ctor";
            inst fn _ctor_i32_Stream0(baseTag: i32, tagNumber: i32, contentStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_IsConstructed() -> bool;
            inst fn get_TagNo() -> i32;
        }
    }
}
