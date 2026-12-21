use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpListenerBasicIdentity")]
cordl_type! {
    #[il2cpp("System.Net", "HttpListenerBasicIdentity", feature = "System+Net+HttpListenerBasicIdentity")]
    class HttpListenerBasicIdentity: crate::System::Security::Principal::GenericIdentity {
        fields {
            pub password: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(username: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(username: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
