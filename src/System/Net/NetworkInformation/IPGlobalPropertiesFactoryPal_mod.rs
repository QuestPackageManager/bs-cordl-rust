use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+IPGlobalPropertiesFactoryPal")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "IPGlobalPropertiesFactoryPal", feature = "System+Net+NetworkInformation+IPGlobalPropertiesFactoryPal")]
    class IPGlobalPropertiesFactoryPal: __il::Il2CppObject {
        methods {
            static fn Create() -> __il::Gc<crate::System::Net::NetworkInformation::IPGlobalProperties>;
        }
    }
}
