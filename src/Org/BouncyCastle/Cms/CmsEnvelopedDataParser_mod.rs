use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsEnvelopedDataParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsEnvelopedDataParser", feature = "Org+BouncyCastle+Cms+CmsEnvelopedDataParser")]
    class CmsEnvelopedDataParser: crate::Org::BouncyCastle::Cms::CmsContentInfoParser {
        fields {
            pub recipientInfoStore: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInformationStore>,
            pub envelopedData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EnvelopedDataParser>,
            pub _encAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub _unprotectedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>,
            pub _attrNotRead: bool,
        }
        methods {
            inst fn GetRecipientInfos() -> __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInformationStore>;
            inst fn GetUnprotectedAttributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            ctor fn New_Il2CppArray0(envelopedData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream1(envelopedData: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_Il2CppArray0(envelopedData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream1(envelopedData: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_EncryptionAlgOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_EncryptionAlgParams() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn get_EncryptionAlgorithmID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
