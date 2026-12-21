use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+MacOsStructs+in6_addr")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.MacOsStructs", "in6_addr", feature = "System+Net+NetworkInformation+MacOsStructs+in6_addr")]
    struct in6_addr {
        fields {
            pub u6_addr8: __il::Gc<__il::Il2CppArray<u8>>,
        }
    }
}
