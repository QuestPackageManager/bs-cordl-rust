use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+EnvelopedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "EnvelopedData", feature = "Org+BouncyCastle+Asn1+Cms+EnvelopedData")]
    class EnvelopedData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub originatorInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>,
            pub recipientInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub encryptedContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>,
            pub unprotectedAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        methods {
            static fn CalculateVersion(originatorInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>, recipientInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, unprotectedAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) -> i32;
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EnvelopedData> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EnvelopedData> = "GetInstance";
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_OriginatorInfo_Asn1Set_EncryptedContentInfo_Asn1Set0(originatorInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>, recipientInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, encryptedContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>, unprotectedAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            ctor fn New_OriginatorInfo_Asn1Set_EncryptedContentInfo_Attributes1(originatorInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>, recipientInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, encryptedContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>, unprotectedAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_OriginatorInfo_Asn1Set_EncryptedContentInfo_Asn1Set0(originatorInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>, recipientInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, encryptedContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>, unprotectedAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn _ctor_OriginatorInfo_Asn1Set_EncryptedContentInfo_Attributes1(originatorInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>, recipientInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, encryptedContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>, unprotectedAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>) = ".ctor";
            inst fn get_EncryptedContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>;
            inst fn get_OriginatorInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>;
            inst fn get_RecipientInfos() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_UnprotectedAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
