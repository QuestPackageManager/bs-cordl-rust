use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+TimeStampedDataParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "TimeStampedDataParser", feature = "Org+BouncyCastle+Asn1+Cms+TimeStampedDataParser")]
    class TimeStampedDataParser: __il::Il2CppObject {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub dataUri: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>,
            pub metaData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::MetaData>,
            pub content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetStringParser>,
            pub temporalEvidence: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Evidence>,
            pub parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampedDataParser>;
            virtual(7) fn GetTemporalEvidence() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Evidence>;
            ctor fn New(parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>);
            inst fn _ctor(parser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>) = ".ctor";
            virtual(6) fn get_Content() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetStringParser>;
            virtual(4) fn get_DataUri() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>;
            virtual(5) fn get_MetaData() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::MetaData>;
        }
    }
}
