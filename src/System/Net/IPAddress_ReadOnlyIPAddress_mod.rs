use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+IPAddress+ReadOnlyIPAddress")]
cordl_type! {
    #[il2cpp("System.Net", "IPAddress/ReadOnlyIPAddress", feature = "System+Net+IPAddress+ReadOnlyIPAddress")]
    class IPAddress_ReadOnlyIPAddress: crate::System::Net::IPAddress {
        methods {
            ctor fn New(newAddress: i64);
            inst fn _ctor(newAddress: i64) = ".ctor";
        }
    }
}
