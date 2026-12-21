use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509ChainPolicy")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509ChainPolicy", feature = "System+Security+Cryptography+X509Certificates+X509ChainPolicy")]
    class X509ChainPolicy: __il::Il2CppObject {
        fields {
            pub apps: __il::Gc<crate::System::Security::Cryptography::OidCollection>,
            pub cert: __il::Gc<crate::System::Security::Cryptography::OidCollection>,
            pub store: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>,
            pub store2: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>,
            pub rflag: crate::System::Security::Cryptography::X509Certificates::X509RevocationFlag,
            pub mode: crate::System::Security::Cryptography::X509Certificates::X509RevocationMode,
            pub timeout: crate::System::TimeSpan,
            pub vflags: crate::System::Security::Cryptography::X509Certificates::X509VerificationFlags,
            pub vtime: crate::System::DateTime,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_ExtraStore() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>;
            inst fn get_RevocationFlag() -> crate::System::Security::Cryptography::X509Certificates::X509RevocationFlag;
            inst fn get_RevocationMode() -> crate::System::Security::Cryptography::X509Certificates::X509RevocationMode;
            inst fn get_VerificationFlags() -> crate::System::Security::Cryptography::X509Certificates::X509VerificationFlags;
            inst fn get_VerificationTime() -> crate::System::DateTime;
            inst fn set_RevocationMode(value: crate::System::Security::Cryptography::X509Certificates::X509RevocationMode);
            inst fn set_VerificationFlags(value: crate::System::Security::Cryptography::X509Certificates::X509VerificationFlags);
        }
    }
}
