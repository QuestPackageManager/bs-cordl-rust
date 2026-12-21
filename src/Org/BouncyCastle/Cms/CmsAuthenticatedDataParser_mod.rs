use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsAuthenticatedDataParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsAuthenticatedDataParser", feature = "Org+BouncyCastle+Cms+CmsAuthenticatedDataParser")]
    class CmsAuthenticatedDataParser: crate::Org::BouncyCastle::Cms::CmsContentInfoParser {
        fields {
            pub _recipientInfoStore: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInformationStore>,
            pub authData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AuthenticatedDataParser>,
            pub macAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub mac: __il::Gc<__il::Il2CppArray<u8>>,
            pub authAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>,
            pub unauthAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>,
            pub authAttrNotRead: bool,
            pub unauthAttrNotRead: bool,
        }
        methods {
            inst fn GetAuthAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            inst fn GetMac() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetRecipientInfos() -> __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInformationStore>;
            inst fn GetUnauthAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            ctor fn New_Il2CppArray0(envelopedData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream1(envelopedData: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_Il2CppArray0(envelopedData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream1(envelopedData: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_MacAlgOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MacAlgParams() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn get_MacAlgorithmID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
