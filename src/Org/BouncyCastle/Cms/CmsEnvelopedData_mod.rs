use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsEnvelopedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsEnvelopedData", feature = "Org+BouncyCastle+Cms+CmsEnvelopedData")]
    class CmsEnvelopedData: __il::Il2CppObject {
        fields {
            pub recipientInfoStore: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInformationStore>,
            pub contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>,
            pub encAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub unprotectedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        methods {
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetRecipientInfos() -> __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInformationStore>;
            inst fn GetUnprotectedAttributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            ctor fn New_ContentInfo2(contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            ctor fn New_Il2CppArray0(envelopedData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream1(envelopedData: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_ContentInfo2(contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            inst fn _ctor_Il2CppArray0(envelopedData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream1(envelopedData: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_ContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>;
            inst fn get_EncryptionAlgOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_EncryptionAlgorithmID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
