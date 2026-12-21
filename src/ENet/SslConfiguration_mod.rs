use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+SslConfiguration")]
cordl_type! {
    #[il2cpp("ENet", "SslConfiguration", feature = "ENet+SslConfiguration")]
    struct SslConfiguration {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub nativeSslConfiguration: crate::ENet::ENetSslConfiguration,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(sslConfiguration: crate::ENet::ENetSslConfiguration) = ".ctor";
            inst fn get_Certificate() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CertificatePath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_HostName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Mode() -> crate::ENet::SslMode;
            inst fn get_NativeSslConfiguration() -> crate::ENet::ENetSslConfiguration;
            inst fn get_PrivateKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PrivateKeyPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_RootCertificate() -> __il::Gc<__il::Il2CppString>;
            inst fn get_RootCertificatePath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ValidateCertificate() -> bool;
            inst fn set_Certificate(value: __il::Gc<__il::Il2CppString>);
            inst fn set_CertificatePath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_HostName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Mode(value: crate::ENet::SslMode);
            inst fn set_NativeSslConfiguration(value: crate::ENet::ENetSslConfiguration);
            inst fn set_PrivateKey(value: __il::Gc<__il::Il2CppString>);
            inst fn set_PrivateKeyPath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_RootCertificate(value: __il::Gc<__il::Il2CppString>);
            inst fn set_RootCertificatePath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ValidateCertificate(value: bool);
        }
    }
}
