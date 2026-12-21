use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsUtilities", feature = "Org+BouncyCastle+Cms+CmsUtilities")]
    class CmsUtilities: __il::Il2CppObject {
        methods {
            static fn CreateBerOctetOutputStream(s: __il::Gc<crate::System::IO::Stream>, tagNo: i32, isExplicit: bool, bufferSize: i32) -> __il::Gc<crate::System::IO::Stream>;
            static fn CreateBerSetFromList(berObjects: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            static fn CreateDerSetFromList(derObjects: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            static fn GetCertificatesFromStore(certStore: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>) -> __il::Gc<crate::System::Collections::IList>;
            static fn GetCrlsFromStore(crlStore: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>) -> __il::Gc<crate::System::Collections::IList>;
            static fn GetIssuerAndSerialNumber(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>;
            static fn GetTbsCertificateStructure(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateStructure>;
            ctor fn New();
            static fn ReadContentInfo_Asn1InputStream2(aIn: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1InputStream>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo> = "ReadContentInfo";
            static fn ReadContentInfo_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo> = "ReadContentInfo";
            static fn ReadContentInfo_Stream1(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo> = "ReadContentInfo";
            static fn StreamToByteArray_Stream0(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<__il::Il2CppArray<u8>> = "StreamToByteArray";
            static fn StreamToByteArray_i32_1(inStream: __il::Gc<crate::System::IO::Stream>, limit: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "StreamToByteArray";
            inst fn _ctor() = ".ctor";
            static fn get_MaximumMemory() -> i32;
        }
    }
}
