use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_X509CertificateUtility")]
cordl_type! {
    #[il2cpp("", "X509CertificateUtility", feature = "X509CertificateUtility")]
    class X509CertificateUtility: __il::Il2CppObject {
        types {
            #[cfg(feature = "X509CertificateUtility+PasswordFinder")]
            pub PasswordFinder = crate::GlobalNamespace::X509CertificateUtility_PasswordFinder;
            #[cfg(feature = "X509CertificateUtility+RSACertificateEncryptionProvider")]
            pub RSACertificateEncryptionProvider = crate::GlobalNamespace::X509CertificateUtility_RSACertificateEncryptionProvider;
        }
        methods {
            static fn GetCertificateEncryptionProvider(privateKeyPem: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::ICertificateEncryptionProvider>;
            static fn GetCertificateList(certificatePem: __il::Gc<__il::Il2CppString>, certificateChainPem: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>>>;
            static fn GetRSACertificateEncryptionProvider(privateKeyPem: __il::Gc<__il::Il2CppString>, passwordFinder: __il::Gc<crate::GlobalNamespace::X509CertificateUtility_PasswordFinder>) -> __il::Gc<crate::GlobalNamespace::X509CertificateUtility_RSACertificateEncryptionProvider>;
        }
    }
}
#[cfg(feature = "cordl_class_X509CertificateUtility+PasswordFinder")]
cordl_type! {
    #[il2cpp("", "X509CertificateUtility/PasswordFinder", feature = "X509CertificateUtility+PasswordFinder")]
    class X509CertificateUtility_PasswordFinder: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::OpenSsl::IPasswordFinder,
        }
        fields {
            pub _password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
        }
        methods {
            inst fn GetPassword() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            ctor fn New_Il2CppArray0(password: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString1(password: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppArray0(password: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString1(password: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_X509CertificateUtility+RSACertificateEncryptionProvider")]
cordl_type! {
    #[il2cpp("", "X509CertificateUtility/RSACertificateEncryptionProvider", feature = "X509CertificateUtility+RSACertificateEncryptionProvider")]
    class X509CertificateUtility_RSACertificateEncryptionProvider: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ICertificateEncryptionProvider,
            crate::System::IDisposable,
        }
        fields {
            pub _signer: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>,
        }
        methods {
            inst fn Dispose();
            ctor fn New(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaPrivateCrtKeyParameters>);
            inst fn SignData(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaPrivateCrtKeyParameters>) = ".ctor";
        }
    }
}
