use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+UnicastIPAddressInformation")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "UnicastIPAddressInformation", feature = "System+Net+NetworkInformation+UnicastIPAddressInformation")]
    class UnicastIPAddressInformation: crate::System::Net::NetworkInformation::IPAddressInformation, contract = UnicastIPAddressInformation_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
