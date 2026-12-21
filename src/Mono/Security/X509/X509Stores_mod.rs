use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+X509Stores")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X509Stores", feature = "Mono+Security+X509+X509Stores")]
    class X509Stores: __il::Il2CppObject {
        fields {
            pub _storePath: __il::Gc<__il::Il2CppString>,
            pub _newFormat: bool,
            pub _trusted: __il::Gc<crate::Mono::Security::X509::X509Store>,
        }
        methods {
            ctor fn New(path: __il::Gc<__il::Il2CppString>, newFormat: bool);
            inst fn Open(storeName: __il::Gc<__il::Il2CppString>, create: bool) -> __il::Gc<crate::Mono::Security::X509::X509Store>;
            inst fn _ctor(path: __il::Gc<__il::Il2CppString>, newFormat: bool) = ".ctor";
            inst fn get_TrustedRoot() -> __il::Gc<crate::Mono::Security::X509::X509Store>;
        }
    }
}
