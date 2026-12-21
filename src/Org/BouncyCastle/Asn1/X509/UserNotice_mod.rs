use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+UserNotice")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "UserNotice", feature = "Org+BouncyCastle+Asn1+X509+UserNotice")]
    class UserNotice: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub noticeRef: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::NoticeReference>,
            pub explicitText: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DisplayText>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::UserNotice>;
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_NoticeReference_DisplayText0(noticeRef: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::NoticeReference>, explicitText: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DisplayText>);
            ctor fn New_NoticeReference_Il2CppString1(noticeRef: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::NoticeReference>, str: __il::Gc<__il::Il2CppString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_NoticeReference_DisplayText0(noticeRef: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::NoticeReference>, explicitText: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DisplayText>) = ".ctor";
            inst fn _ctor_NoticeReference_Il2CppString1(noticeRef: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::NoticeReference>, str: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(7) fn get_ExplicitText() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DisplayText>;
            virtual(6) fn get_NoticeRef() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::NoticeReference>;
        }
    }
}
