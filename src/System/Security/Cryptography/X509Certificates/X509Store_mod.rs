use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Store")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Store", feature = "System+Security+Cryptography+X509Certificates+X509Store")]
    class X509Store: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _location: crate::System::Security::Cryptography::X509Certificates::StoreLocation,
            pub list: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>,
            pub _flags: crate::System::Security::Cryptography::X509Certificates::OpenFlags,
            pub store: __il::Gc<crate::Mono::Security::X509::X509Store>,
        }
        methods {
            inst fn Close();
            inst fn Dispose();
            ctor fn New(storeName: crate::System::Security::Cryptography::X509Certificates::StoreName, storeLocation: crate::System::Security::Cryptography::X509Certificates::StoreLocation);
            inst fn Open(flags: crate::System::Security::Cryptography::X509Certificates::OpenFlags);
            inst fn _ctor(storeName: crate::System::Security::Cryptography::X509Certificates::StoreName, storeLocation: crate::System::Security::Cryptography::X509Certificates::StoreLocation) = ".ctor";
            inst fn get_Certificates() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>;
            inst fn get_Factory() -> __il::Gc<crate::Mono::Security::X509::X509Stores>;
            inst fn get_Store() -> __il::Gc<crate::Mono::Security::X509::X509Store>;
        }
    }
}
