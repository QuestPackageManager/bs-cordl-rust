use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+AuthenticationSchemeSelector")]
cordl_type! {
    #[il2cpp("System.Net", "AuthenticationSchemeSelector", feature = "System+Net+AuthenticationSchemeSelector")]
    class AuthenticationSchemeSelector: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(httpRequest: __il::Gc<crate::System::Net::HttpListenerRequest>) -> crate::System::Net::AuthenticationSchemes;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
