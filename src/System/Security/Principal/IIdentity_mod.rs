use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+IIdentity")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "IIdentity", feature = "System+Security+Principal+IIdentity")]
    interface IIdentity, contract = IIdentity_Methods {
        methods {
            virtual(1) fn get_AuthenticationType() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
