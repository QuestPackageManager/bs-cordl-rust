use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsAuthEnvelopedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsAuthEnvelopedData", feature = "Org+BouncyCastle+Cms+CmsAuthEnvelopedData")]
    class CmsAuthEnvelopedData: __il::Il2CppObject {
        fields {
            pub recipientInfoStore: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInformationStore>,
            pub contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>,
            pub originator: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>,
            pub authEncAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub authAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub mac: __il::Gc<__il::Il2CppArray<u8>>,
            pub unauthAttrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Cms+CmsAuthEnvelopedData+AuthEnvelopedSecureReadable")]
            pub AuthEnvelopedSecureReadable = crate::Org::BouncyCastle::Cms::CmsAuthEnvelopedData_AuthEnvelopedSecureReadable;
        }
        methods {
            ctor fn New_ContentInfo2(contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            ctor fn New_Il2CppArray0(authEnvData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream1(authEnvData: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor_ContentInfo2(contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            inst fn _ctor_Il2CppArray0(authEnvData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream1(authEnvData: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Cms+CmsAuthEnvelopedData+AuthEnvelopedSecureReadable"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsAuthEnvelopedData/AuthEnvelopedSecureReadable", feature = "Org+BouncyCastle+Cms+CmsAuthEnvelopedData+AuthEnvelopedSecureReadable")]
    class CmsAuthEnvelopedData_AuthEnvelopedSecureReadable: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::CmsSecureReadable,
        }
        fields {
            pub parent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAuthEnvelopedData>,
        }
        methods {
            inst fn GetReadable(key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsReadable>;
            ctor fn New(parent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAuthEnvelopedData>);
            inst fn _ctor(parent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAuthEnvelopedData>) = ".ctor";
            inst fn get_Algorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_CryptoObject() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
