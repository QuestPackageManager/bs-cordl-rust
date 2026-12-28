use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+ProtocolType")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "ProtocolType")]
    enum ProtocolType: i32 {
        IP = 0i32,
        Icmp = 1i32,
        Igmp = 2i32,
        Ggp = 3i32,
        IPv4 = 4i32,
        Tcp = 6i32,
        Pup = 12i32,
        Udp = 17i32,
        Idp = 22i32,
        IPv6 = 41i32,
        IPv6RoutingHeader = 43i32,
        IPv6FragmentHeader = 44i32,
        IPSecEncapsulatingSecurityPayload = 50i32,
        IPSecAuthenticationHeader = 51i32,
        IcmpV6 = 58i32,
        IPv6NoNextHeader = 59i32,
        IPv6DestinationOptions = 60i32,
        ND = 77i32,
        Raw = 255i32,
        Ipx = 1000i32,
        Spx = 1256i32,
        SpxII = 1257i32,
        Unknown = -1i32,
        ;
        IPv6HopByHopOptions = IP,
        Unspecified = IP,
    }
}
