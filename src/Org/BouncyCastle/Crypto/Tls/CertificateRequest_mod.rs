use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+CertificateRequest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "CertificateRequest", feature = "Org+BouncyCastle+Crypto+Tls+CertificateRequest")]
    class CertificateRequest: __il::Il2CppObject {
        fields {
            pub mCertificateTypes: __il::Gc<__il::Il2CppArray<u8>>,
            pub mSupportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>,
            pub mCertificateAuthorities: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            virtual(7) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New(certificateTypes: __il::Gc<__il::Il2CppArray<u8>>, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, certificateAuthorities: __il::Gc<crate::System::Collections::IList>);
            static fn Parse(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>;
            inst fn _ctor(certificateTypes: __il::Gc<__il::Il2CppArray<u8>>, supportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>, certificateAuthorities: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            virtual(6) fn get_CertificateAuthorities() -> __il::Gc<crate::System::Collections::IList>;
            virtual(4) fn get_CertificateTypes() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(5) fn get_SupportedSignatureAlgorithms() -> __il::Gc<crate::System::Collections::IList>;
        }
    }
}
