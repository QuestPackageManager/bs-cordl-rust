use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+FreeBSDNetworkInterfaceAPI")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "FreeBSDNetworkInterfaceAPI", feature = "System+Net+NetworkInformation+FreeBSDNetworkInterfaceAPI")]
    class FreeBSDNetworkInterfaceAPI: crate::System::Net::NetworkInformation::MacOsNetworkInterfaceAPI {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
