use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+EncryptedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "EncryptedData", feature = "Org+BouncyCastle+Asn1+Cms+EncryptedData")]
    class EncryptedData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub encryptedContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>,
            pub unprotectedAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedData>;
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_EncryptedContentInfo0(encInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>);
            ctor fn New_EncryptedContentInfo_Asn1Set1(encInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>, unprotectedAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_EncryptedContentInfo0(encInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>) = ".ctor";
            inst fn _ctor_EncryptedContentInfo_Asn1Set1(encInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>, unprotectedAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            virtual(7) fn get_EncryptedContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfo>;
            virtual(8) fn get_UnprotectedAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            virtual(6) fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
