use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+LinuxNetworkInterface")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "LinuxNetworkInterface", feature = "System+Net+NetworkInformation+LinuxNetworkInterface")]
    class LinuxNetworkInterface: crate::System::Net::NetworkInformation::UnixNetworkInterface {
        fields {
            pub iface_path: __il::Gc<__il::Il2CppString>,
            pub iface_operstate_path: __il::Gc<__il::Il2CppString>,
            pub iface_flags_path: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(5) fn GetIPProperties() -> __il::Gc<crate::System::Net::NetworkInformation::IPInterfaceProperties>;
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            static fn ReadLine(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_IfacePath() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_OperationalStatus() -> crate::System::Net::NetworkInformation::OperationalStatus;
            static fn unitydroid_get_network_interface_up_state(ifname: __il::Gc<__il::Il2CppString>, is_up: __il::ByRefMut<bool>) -> bool;
        }
    }
}
