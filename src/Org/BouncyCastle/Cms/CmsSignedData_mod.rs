use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsSignedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsSignedData", feature = "Org+BouncyCastle+Cms+CmsSignedData")]
    class CmsSignedData: __il::Il2CppObject {
        fields {
            pub signedContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>,
            pub signedData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignedData>,
            pub contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>,
            pub signerInfoStore: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformationStore>,
            pub attrCertStore: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>,
            pub certificateStore: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>,
            pub crlStore: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>,
            pub hashes: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            inst fn GetAttributeCertificates(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn GetCertificates(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn GetCrls(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn GetEncoded_0() -> __il::Gc<__il::Il2CppArray<u8>> = "GetEncoded";
            inst fn GetEncoded_Il2CppString1(encoding: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetEncoded";
            inst fn GetSignerInfos() -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformationStore>;
            ctor fn New_CmsProcessable_ContentInfo6(signedContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, sigData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            ctor fn New_CmsProcessable_Il2CppArray2(signedContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, sigBlock: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_CmsProcessable_Stream4(signedContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, sigData: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_CmsSignedData0(c: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData>);
            ctor fn New_ContentInfo8(sigData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            ctor fn New_IDictionary_ContentInfo7(hashes: __il::Gc<crate::System::Collections::IDictionary>, sigData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            ctor fn New_IDictionary_Il2CppArray3(hashes: __il::Gc<crate::System::Collections::IDictionary>, sigBlock: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray1(sigBlock: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream5(sigData: __il::Gc<crate::System::IO::Stream>);
            static fn ReplaceCertificatesAndCrls(signedData: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData>, x509Certs: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>, x509Crls: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>, x509AttrCerts: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData>;
            static fn ReplaceSigners(signedData: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData>, signerInformationStore: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformationStore>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData>;
            inst fn _ctor_CmsProcessable_ContentInfo6(signedContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, sigData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            inst fn _ctor_CmsProcessable_Il2CppArray2(signedContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, sigBlock: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_CmsProcessable_Stream4(signedContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, sigData: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_CmsSignedData0(c: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData>) = ".ctor";
            inst fn _ctor_ContentInfo8(sigData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            inst fn _ctor_IDictionary_ContentInfo7(hashes: __il::Gc<crate::System::Collections::IDictionary>, sigData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            inst fn _ctor_IDictionary_Il2CppArray3(hashes: __il::Gc<crate::System::Collections::IDictionary>, sigBlock: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray1(sigBlock: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream5(sigData: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_ContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>;
            inst fn get_SignedContent() -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>;
            inst fn get_SignedContentType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_SignedContentTypeOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> i32;
        }
    }
}
