use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+AddressFamily")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "AddressFamily")]
    enum AddressFamily: i32 {
        Unspecified = 0i32,
        Unix = 1i32,
        InterNetwork = 2i32,
        ImpLink = 3i32,
        Pup = 4i32,
        Chaos = 5i32,
        Ipx = 6i32,
        Iso = 7i32,
        Ecma = 8i32,
        DataKit = 9i32,
        Ccitt = 10i32,
        Sna = 11i32,
        DecNet = 12i32,
        DataLink = 13i32,
        Lat = 14i32,
        HyperChannel = 15i32,
        AppleTalk = 16i32,
        NetBios = 17i32,
        VoiceView = 18i32,
        FireFox = 19i32,
        Banyan = 21i32,
        Atm = 22i32,
        InterNetworkV6 = 23i32,
        Cluster = 24i32,
        Ieee12844 = 25i32,
        Irda = 26i32,
        NetworkDesigners = 28i32,
        Max = 29i32,
        Unknown = -1i32,
        ;
        NS = Ipx,
        Osi = Iso,
    }
}
