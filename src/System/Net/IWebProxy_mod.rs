use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+IWebProxy")]
cordl_type! {
    #[il2cpp("System.Net", "IWebProxy", feature = "System+Net+IWebProxy")]
    interface IWebProxy, contract = IWebProxy_Methods {
        methods {
            virtual(0) fn GetProxy(destination: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::System::Uri>;
            virtual(1) fn IsBypassed(host: __il::Gc<crate::System::Uri>) -> bool;
            virtual(2) fn get_Credentials() -> __il::Gc<crate::System::Net::ICredentials>;
        }
    }
}
