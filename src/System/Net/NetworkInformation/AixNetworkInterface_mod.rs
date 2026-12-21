use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+AixNetworkInterface")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "AixNetworkInterface", feature = "System+Net+NetworkInformation+AixNetworkInterface")]
    class AixNetworkInterface: crate::System::Net::NetworkInformation::UnixNetworkInterface, fields_at = 0x34 {
        fields {
            pub _ifa_flags: u32,
            pub _ifru_mtu: i32,
        }
        methods {
            virtual(5) fn GetIPProperties() -> __il::Gc<crate::System::Net::NetworkInformation::IPInterfaceProperties>;
            ctor fn New(name: __il::Gc<__il::Il2CppString>, ifa_flags: u32, ifru_mtu: i32);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, ifa_flags: u32, ifru_mtu: i32) = ".ctor";
            virtual(6) fn get_OperationalStatus() -> crate::System::Net::NetworkInformation::OperationalStatus;
        }
    }
}
