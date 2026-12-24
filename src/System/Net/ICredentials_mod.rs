use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ICredentials")]
cordl_type! {
    #[il2cpp("System.Net", "ICredentials", feature = "System+Net+ICredentials")]
    interface ICredentials, contract = ICredentials_Methods {
        methods {
            virtual(0) fn GetCredential(uri: __il::Gc<crate::System::Uri>, authType: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::NetworkCredential>;
        }
    }
}
