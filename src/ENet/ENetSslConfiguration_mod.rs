use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+ENetSslConfiguration")]
cordl_type! {
    #[il2cpp("ENet", "ENetSslConfiguration", feature = "ENet+ENetSslConfiguration")]
    struct ENetSslConfiguration {
        fields {
            pub mode: crate::ENet::SslMode,
            pub certificatePath: __il::Gc<__il::Il2CppString>,
            pub certificate: __il::Gc<__il::Il2CppString>,
            pub privateKeyPath: __il::Gc<__il::Il2CppString>,
            pub privateKey: __il::Gc<__il::Il2CppString>,
            pub validateCertificate: i32,
            pub rootCertificatePath: __il::Gc<__il::Il2CppString>,
            pub rootCertificate: __il::Gc<__il::Il2CppString>,
            pub hostName: __il::Gc<__il::Il2CppString>,
        }
    }
}
