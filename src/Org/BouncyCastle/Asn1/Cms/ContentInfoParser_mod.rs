use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+ContentInfoParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "ContentInfoParser", feature = "Org+BouncyCastle+Asn1+Cms+ContentInfoParser")]
    class ContentInfoParser: __il::Il2CppObject {
        fields {
            pub contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObjectParser>,
        }
        methods {
            inst fn GetContent(tag: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>);
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>) = ".ctor";
            inst fn get_ContentType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
