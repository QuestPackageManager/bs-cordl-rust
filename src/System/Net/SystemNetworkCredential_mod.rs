use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+SystemNetworkCredential")]
cordl_type! {
    #[il2cpp("System.Net", "SystemNetworkCredential", feature = "System+Net+SystemNetworkCredential")]
    class SystemNetworkCredential: crate::System::Net::NetworkCredential {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
