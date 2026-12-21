use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsAuthenticatedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsAuthenticatedData", feature = "Org+BouncyCastle+Cms+CmsAuthenticatedData")]
    class CmsAuthenticatedData: __il::Il2CppObject {
        fields {
            pub recipientInfoStore: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInformationStore>,
            pub contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>,
            pub macAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub authAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub unauthAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub mac: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetAuthAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetMac() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetRecipientInfos() -> __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInformationStore>;
            inst fn GetUnauthAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            ctor fn New_ContentInfo2(contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            ctor fn New_Il2CppArray0(authData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream1(authData: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_ContentInfo2(contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            inst fn _ctor_Il2CppArray0(authData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream1(authData: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_ContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>;
            inst fn get_MacAlgOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MacAlgorithmID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
