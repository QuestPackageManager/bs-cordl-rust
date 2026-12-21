use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+MetaData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "MetaData", feature = "Org+BouncyCastle+Asn1+Cms+MetaData")]
    class MetaData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub hashProtected: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>,
            pub fileName: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>,
            pub mediaType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>,
            pub otherMetaData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::MetaData>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerBoolean_DerUtf8String_DerIA5String_Attributes0(hashProtected: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>, fileName: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>, mediaType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>, otherMetaData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerBoolean_DerUtf8String_DerIA5String_Attributes0(hashProtected: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>, fileName: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>, mediaType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>, otherMetaData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>) = ".ctor";
            virtual(7) fn get_FileName() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>;
            virtual(6) fn get_IsHashProtected() -> bool;
            virtual(8) fn get_MediaType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String>;
            virtual(9) fn get_OtherMetaData() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>;
        }
    }
}
