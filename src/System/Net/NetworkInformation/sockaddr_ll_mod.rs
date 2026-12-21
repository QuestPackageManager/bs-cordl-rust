use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+sockaddr_ll")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "sockaddr_ll", feature = "System+Net+NetworkInformation+sockaddr_ll")]
    struct sockaddr_ll {
        fields {
            pub sll_family: u16,
            pub sll_protocol: u16,
            pub sll_ifindex: i32,
            pub sll_hatype: u16,
            pub sll_pkttype: u8,
            pub sll_halen: u8,
            pub sll_addr: __il::Gc<__il::Il2CppArray<u8>>,
        }
    }
}
