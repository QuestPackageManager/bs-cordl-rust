use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509CertificateParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509CertificateParser", feature = "Org+BouncyCastle+X509+X509CertificateParser")]
    class X509CertificateParser: __il::Il2CppObject {
        fields {
            pub sData: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub sDataObjectCount: i32,
            pub currentStream: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            virtual(4) fn CreateX509Certificate(c: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
            inst fn GetCertificate() -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
            ctor fn New();
            inst fn ReadCertificate_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate> = "ReadCertificate";
            inst fn ReadCertificate_Stream1(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate> = "ReadCertificate";
            inst fn ReadCertificates_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Collections::ICollection> = "ReadCertificates";
            inst fn ReadCertificates_Stream1(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::Collections::ICollection> = "ReadCertificates";
            inst fn ReadDerCertificate(dIn: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1InputStream>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
            inst fn ReadPemCertificate(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
            inst fn _ctor() = ".ctor";
        }
    }
}
