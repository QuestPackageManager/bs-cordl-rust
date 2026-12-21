use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+Certificate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "Certificate", feature = "Org+BouncyCastle+Crypto+Tls+Certificate")]
    class Certificate: __il::Il2CppObject {
        fields {
            pub mCertificateList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>>>,
        }
        methods {
            virtual(9) fn CloneCertificateList() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>>>;
            virtual(8) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            virtual(5) fn GetCertificateAt(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>;
            virtual(4) fn GetCertificateList() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>>>;
            ctor fn New(certificateList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>>>);
            static fn Parse(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>;
            inst fn _ctor(certificateList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure>>>) = ".ctor";
            virtual(7) fn get_IsEmpty() -> bool;
            virtual(6) fn get_Length() -> i32;
        }
    }
}
