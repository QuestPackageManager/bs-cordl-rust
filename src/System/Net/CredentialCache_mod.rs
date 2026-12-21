use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+CredentialCache")]
cordl_type! {
    #[il2cpp("System.Net", "CredentialCache", feature = "System+Net+CredentialCache")]
    class CredentialCache: __il::Il2CppObject {
        methods {
            static fn get_DefaultCredentials() -> __il::Gc<crate::System::Net::ICredentials>;
            static fn get_DefaultNetworkCredentials() -> __il::Gc<crate::System::Net::NetworkCredential>;
        }
    }
}
