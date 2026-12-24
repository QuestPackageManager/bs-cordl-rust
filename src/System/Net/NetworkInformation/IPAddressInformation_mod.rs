use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+IPAddressInformation")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "IPAddressInformation", feature = "System+Net+NetworkInformation+IPAddressInformation")]
    class IPAddressInformation: __il::Il2CppObject, contract = IPAddressInformation_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_Address() -> __il::Gc<crate::System::Net::IPAddress>;
        }
    }
}
