use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+OpenSsl+PemReader")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.OpenSsl", "PemReader", feature = "Org+BouncyCastle+OpenSsl+PemReader")]
    class PemReader: crate::Org::BouncyCastle::Utilities::IO::Pem::PemReader {
        fields {
            pub pFinder: __il::Gc<crate::Org::BouncyCastle::OpenSsl::IPasswordFinder>,
        }
        methods {
            static fn GetCurveParameters(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::X9ECParameters>;
            ctor fn New_IPasswordFinder1(reader: __il::Gc<crate::System::IO::TextReader>, pFinder: __il::Gc<crate::Org::BouncyCastle::OpenSsl::IPasswordFinder>);
            ctor fn New_TextReader0(reader: __il::Gc<crate::System::IO::TextReader>);
            inst fn ReadAttributeCertificate(pemObject: __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>) -> __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>;
            inst fn ReadCertificate(pemObject: __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
            inst fn ReadCertificateRequest(pemObject: __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>) -> __il::Gc<crate::Org::BouncyCastle::Pkcs::Pkcs10CertificationRequest>;
            inst fn ReadCrl(pemObject: __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Crl>;
            inst fn ReadObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadPkcs7(pemObject: __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>;
            inst fn ReadPrivateKey(pemObject: __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadPublicKey(pemObject: __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            inst fn ReadRsaPublicKey(pemObject: __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            inst fn _ctor_IPasswordFinder1(reader: __il::Gc<crate::System::IO::TextReader>, pFinder: __il::Gc<crate::Org::BouncyCastle::OpenSsl::IPasswordFinder>) = ".ctor";
            inst fn _ctor_TextReader0(reader: __il::Gc<crate::System::IO::TextReader>) = ".ctor";
        }
    }
}
