use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+UnixIPGlobalProperties")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "UnixIPGlobalProperties", feature = "System+Net+NetworkInformation+UnixIPGlobalProperties")]
    class UnixIPGlobalProperties: crate::System::Net::NetworkInformation::CommonUnixIPGlobalProperties {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
