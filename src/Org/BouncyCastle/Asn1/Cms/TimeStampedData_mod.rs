use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+TimeStampedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "TimeStampedData", feature = "Org+BouncyCastle+Asn1+Cms+TimeStampedData")]
    class TimeStampedData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub dataUri: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>,
            pub metaData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::MetaData>,
            pub content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub temporalEvidence: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Evidence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampedData>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerIA5String_MetaData_Asn1OctetString_Evidence0(dataUri: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>, metaData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::MetaData>, content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, temporalEvidence: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Evidence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerIA5String_MetaData_Asn1OctetString_Evidence0(dataUri: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>, metaData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::MetaData>, content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, temporalEvidence: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Evidence>) = ".ctor";
            inst fn get_Content() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            virtual(6) fn get_DataUri() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>;
            inst fn get_MetaData() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::MetaData>;
            inst fn get_TemporalEvidence() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Evidence>;
        }
    }
}
