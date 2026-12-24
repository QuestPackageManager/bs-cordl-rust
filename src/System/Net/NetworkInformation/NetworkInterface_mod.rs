use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+NetworkInterface")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "NetworkInterface", feature = "System+Net+NetworkInformation+NetworkInterface")]
    class NetworkInterface: __il::Il2CppObject, contract = NetworkInterface_Methods {
        methods {
            static fn GetAllNetworkInterfaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::NetworkInformation::NetworkInterface>>>;
            virtual(5) fn GetIPProperties() -> __il::Gc<crate::System::Net::NetworkInformation::IPInterfaceProperties>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_NetworkInterfaceType() -> crate::System::Net::NetworkInformation::NetworkInterfaceType;
            virtual(6) fn get_OperationalStatus() -> crate::System::Net::NetworkInformation::OperationalStatus;
        }
    }
}
