use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+OtherRecipientInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "OtherRecipientInfo", feature = "Org+BouncyCastle+Asn1+Cms+OtherRecipientInfo")]
    class OtherRecipientInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub oriType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub oriValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OtherRecipientInfo> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OtherRecipientInfo> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable0(oriType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, oriValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable0(oriType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, oriValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            virtual(6) fn get_OriType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            virtual(7) fn get_OriValue() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
