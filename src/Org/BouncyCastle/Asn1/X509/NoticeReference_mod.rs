use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+NoticeReference")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "NoticeReference", feature = "Org+BouncyCastle+Asn1+X509+NoticeReference")]
    class NoticeReference: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub organization: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DisplayText>,
            pub noticeNumbers: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn ConvertVector(numbers: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::NoticeReference>;
            virtual(7) fn GetNoticeNumbers() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>>>;
            ctor fn New_Asn1Sequence3(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DisplayText_Asn1EncodableVector2(organization: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DisplayText>, noticeNumbers: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>);
            ctor fn New_Il2CppString_Asn1EncodableVector1(organization: __il::Gc<__il::Il2CppString>, noticeNumbers: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>);
            ctor fn New_Il2CppString_IList0(organization: __il::Gc<__il::Il2CppString>, numbers: __il::Gc<crate::System::Collections::IList>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence3(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DisplayText_Asn1EncodableVector2(organization: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DisplayText>, noticeNumbers: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) = ".ctor";
            inst fn _ctor_Il2CppString_Asn1EncodableVector1(organization: __il::Gc<__il::Il2CppString>, noticeNumbers: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) = ".ctor";
            inst fn _ctor_Il2CppString_IList0(organization: __il::Gc<__il::Il2CppString>, numbers: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            virtual(6) fn get_Organization() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DisplayText>;
        }
    }
}
