use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+IPPacketInformation")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "IPPacketInformation", feature = "System+Net+Sockets+IPPacketInformation")]
    struct IPPacketInformation {
        fields {
            pub address: __il::Gc<crate::System::Net::IPAddress>,
            pub networkInterface: i32,
        }
        methods {
            virtual(0) fn Equals(comparand: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
