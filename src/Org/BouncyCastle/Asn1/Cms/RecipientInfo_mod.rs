use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+RecipientInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "RecipientInfo", feature = "Org+BouncyCastle+Asn1+Cms+RecipientInfo")]
    class RecipientInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub info: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientInfo>;
            inst fn GetKekInfo(o: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekRecipientInfo>;
            ctor fn New_Asn1Object5(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>);
            ctor fn New_KekRecipientInfo2(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekRecipientInfo>);
            ctor fn New_KeyAgreeRecipientInfo1(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientInfo>);
            ctor fn New_KeyTransRecipientInfo0(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyTransRecipientInfo>);
            ctor fn New_OtherRecipientInfo4(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OtherRecipientInfo>);
            ctor fn New_PasswordRecipientInfo3(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::PasswordRecipientInfo>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Object5(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) = ".ctor";
            inst fn _ctor_KekRecipientInfo2(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekRecipientInfo>) = ".ctor";
            inst fn _ctor_KeyAgreeRecipientInfo1(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientInfo>) = ".ctor";
            inst fn _ctor_KeyTransRecipientInfo0(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyTransRecipientInfo>) = ".ctor";
            inst fn _ctor_OtherRecipientInfo4(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OtherRecipientInfo>) = ".ctor";
            inst fn _ctor_PasswordRecipientInfo3(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::PasswordRecipientInfo>) = ".ctor";
            inst fn get_Info() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            inst fn get_IsTagged() -> bool;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
