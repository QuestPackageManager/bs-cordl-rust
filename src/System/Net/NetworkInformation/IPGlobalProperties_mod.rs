use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+IPGlobalProperties")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "IPGlobalProperties", feature = "System+Net+NetworkInformation+IPGlobalProperties")]
    class IPGlobalProperties: __il::Il2CppObject, contract = IPGlobalProperties_Methods {
        methods {
            static fn GetIPGlobalProperties() -> __il::Gc<crate::System::Net::NetworkInformation::IPGlobalProperties>;
            static fn InternalGetIPGlobalProperties() -> __il::Gc<crate::System::Net::NetworkInformation::IPGlobalProperties>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_DomainName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
