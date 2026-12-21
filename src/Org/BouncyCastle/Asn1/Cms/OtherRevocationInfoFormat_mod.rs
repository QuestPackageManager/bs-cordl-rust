use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+OtherRevocationInfoFormat")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "OtherRevocationInfoFormat", feature = "Org+BouncyCastle+Asn1+Cms+OtherRevocationInfoFormat")]
    class OtherRevocationInfoFormat: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub otherRevInfoFormat: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub otherRevInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OtherRevocationInfoFormat> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OtherRevocationInfoFormat> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable0(otherRevInfoFormat: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, otherRevInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable0(otherRevInfoFormat: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, otherRevInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            virtual(7) fn get_Info() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            virtual(6) fn get_InfoFormat() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
