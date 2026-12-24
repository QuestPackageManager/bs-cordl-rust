use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+IWebRequestCreate")]
cordl_type! {
    #[il2cpp("System.Net", "IWebRequestCreate", feature = "System+Net+IWebRequestCreate")]
    interface IWebRequestCreate, contract = IWebRequestCreate_Methods {
        methods {
            virtual(0) fn Create(uri: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::System::Net::WebRequest>;
        }
    }
}
