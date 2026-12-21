use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509AttrCertParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509AttrCertParser", feature = "Org+BouncyCastle+X509+X509AttrCertParser")]
    class X509AttrCertParser: __il::Il2CppObject {
        fields {
            pub sData: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub sDataObjectCount: i32,
            pub currentStream: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            inst fn GetCertificate() -> __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>;
            ctor fn New();
            inst fn ReadAttrCert_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate> = "ReadAttrCert";
            inst fn ReadAttrCert_Stream1(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate> = "ReadAttrCert";
            inst fn ReadAttrCerts_Il2CppArray0(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Collections::ICollection> = "ReadAttrCerts";
            inst fn ReadAttrCerts_Stream1(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::Collections::ICollection> = "ReadAttrCerts";
            inst fn ReadDerCertificate(dIn: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1InputStream>) -> __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>;
            inst fn ReadPemCertificate(inStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>;
            inst fn _ctor() = ".ctor";
        }
    }
}
