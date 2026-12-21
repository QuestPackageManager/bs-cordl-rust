use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+UnixNoLibCIPGlobalProperties")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "UnixNoLibCIPGlobalProperties", feature = "System+Net+NetworkInformation+UnixNoLibCIPGlobalProperties")]
    class UnixNoLibCIPGlobalProperties: crate::System::Net::NetworkInformation::UnixIPGlobalProperties {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_DomainName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
