use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+UnixIPGlobalPropertiesFactoryPal")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "UnixIPGlobalPropertiesFactoryPal", feature = "System+Net+NetworkInformation+UnixIPGlobalPropertiesFactoryPal")]
    class UnixIPGlobalPropertiesFactoryPal: __il::Il2CppObject {
        methods {
            static fn Create() -> __il::Gc<crate::System::Net::NetworkInformation::IPGlobalProperties>;
            static fn get_PlatformNeedsLibCWorkaround() -> bool;
        }
    }
}
