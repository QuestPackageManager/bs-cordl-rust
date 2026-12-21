use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+LinuxUnicastIPAddressInformation")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "LinuxUnicastIPAddressInformation", feature = "System+Net+NetworkInformation+LinuxUnicastIPAddressInformation")]
    class LinuxUnicastIPAddressInformation: crate::System::Net::NetworkInformation::UnicastIPAddressInformation {
        fields {
            pub address: __il::Gc<crate::System::Net::IPAddress>,
        }
        methods {
            ctor fn New(address: __il::Gc<crate::System::Net::IPAddress>);
            inst fn _ctor(address: __il::Gc<crate::System::Net::IPAddress>) = ".ctor";
            virtual(4) fn get_Address() -> __il::Gc<crate::System::Net::IPAddress>;
        }
    }
}
