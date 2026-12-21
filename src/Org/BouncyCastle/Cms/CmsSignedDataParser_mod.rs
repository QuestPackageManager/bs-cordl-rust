use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsSignedDataParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsSignedDataParser", feature = "Org+BouncyCastle+Cms+CmsSignedDataParser")]
    class CmsSignedDataParser: crate::Org::BouncyCastle::Cms::CmsContentInfoParser {
        fields {
            pub _signedData: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignedDataParser>,
            pub _signedContentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub _signedContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsTypedStream>,
            pub _digests: __il::Gc<crate::System::Collections::IDictionary>,
            pub _digestOids: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub _signerInfoStore: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformationStore>,
            pub _certSet: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub _crlSet: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub _isCertCrlParsed: bool,
            pub _attributeStore: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>,
            pub _certificateStore: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>,
            pub _crlStore: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>,
        }
        methods {
            static fn GetAsn1Set(asn1SetParser: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn GetAttributeCertificates(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn GetCertificates(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn GetCrls(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn GetSignedContent() -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsTypedStream>;
            inst fn GetSignerInfos() -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformationStore>;
            ctor fn New_CmsTypedStream_Il2CppArray1(signedContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsTypedStream>, sigBlock: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_CmsTypedStream_Stream3(signedContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsTypedStream>, sigData: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_Il2CppArray0(sigBlock: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream2(sigData: __il::Gc<crate::System::IO::Stream>);
            inst fn PopulateCertCrlSets();
            static fn ReplaceCertificatesAndCrls(original: __il::Gc<crate::System::IO::Stream>, x509Certs: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>, x509Crls: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>, x509AttrCerts: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>, outStr: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream>;
            static fn ReplaceSigners(original: __il::Gc<crate::System::IO::Stream>, signerInformationStore: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformationStore>, outStr: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream>;
            inst fn _ctor_CmsTypedStream_Il2CppArray1(signedContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsTypedStream>, sigBlock: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_CmsTypedStream_Stream3(signedContent: __il::Gc<crate::Org::BouncyCastle::Cms::CmsTypedStream>, sigData: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_Il2CppArray0(sigBlock: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream2(sigData: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_DigestOids() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn get_SignedContentType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_Version() -> i32;
        }
    }
}
