use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NclUtilities")]
cordl_type! {
    #[il2cpp("System.Net", "NclUtilities", feature = "System+Net+NclUtilities")]
    class NclUtilities: __il::Il2CppObject {
        methods {
            static fn GetLocalHost() -> __il::Gc<crate::System::Net::IPHostEntry>;
            static fn IsAddressLocal(ipAddress: __il::Gc<crate::System::Net::IPAddress>) -> bool;
            static fn IsFatal(exception: __il::Gc<crate::System::Exception>) -> bool;
            static fn get_LocalAddresses() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::IPAddress>>>;
            static fn get_LocalAddressesLock() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
