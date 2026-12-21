use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+AuthEnvelopedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "AuthEnvelopedData", feature = "Org+BouncyCastle+Asn1+Cms+AuthEnvelopedData")]
    class AuthEnvelopedData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub originatorInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>,
            pub recipientInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub authEncryptedContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>,
            pub authAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub mac: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub unauthAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AuthEnvelopedData> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AuthEnvelopedData> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_OriginatorInfo_Asn1Set_EncryptedContentInfo_Asn1Set_Asn1OctetString_Asn1Set0(originatorInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>, recipientInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, authEncryptedContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>, authAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, mac: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, unauthAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_OriginatorInfo_Asn1Set_EncryptedContentInfo_Asn1Set_Asn1OctetString_Asn1Set0(originatorInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>, recipientInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, authEncryptedContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>, authAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, mac: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, unauthAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn get_AuthAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_AuthEncryptedContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>;
            inst fn get_Mac() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_OriginatorInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>;
            inst fn get_RecipientInfos() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_UnauthAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
