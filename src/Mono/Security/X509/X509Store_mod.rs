use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+X509Store")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X509Store", feature = "Mono+Security+X509+X509Store")]
    class X509Store: __il::Il2CppObject {
        fields {
            pub _storePath: __il::Gc<__il::Il2CppString>,
            pub _certificates: __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>,
            pub _crls: __il::Gc<crate::System::Collections::ArrayList>,
            pub _crl: bool,
            pub _newFormat: bool,
        }
        methods {
            inst fn BuildCertificatesCollection(storeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>;
            inst fn BuildCrlsCollection(storeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn CheckStore(path: __il::Gc<__il::Il2CppString>, throwException: bool) -> bool;
            inst fn Load(filename: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn LoadCertificate(filename: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Mono::Security::X509::X509Certificate>;
            inst fn LoadCrl(filename: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Mono::Security::X509::X509Crl>;
            ctor fn New(path: __il::Gc<__il::Il2CppString>, crl: bool, newFormat: bool);
            inst fn _ctor(path: __il::Gc<__il::Il2CppString>, crl: bool, newFormat: bool) = ".ctor";
            inst fn get_Certificates() -> __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>;
            inst fn get_Crls() -> __il::Gc<crate::System::Collections::ArrayList>;
        }
    }
}
