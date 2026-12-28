use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+NetworkInterfaceType")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "NetworkInterfaceType")]
    enum NetworkInterfaceType: i32 {
        Unknown = 1i32,
        Ethernet = 6i32,
        TokenRing = 9i32,
        Fddi = 15i32,
        BasicIsdn = 20i32,
        PrimaryIsdn = 21i32,
        Ppp = 23i32,
        Loopback = 24i32,
        Ethernet3Megabit = 26i32,
        Slip = 28i32,
        Atm = 37i32,
        GenericModem = 48i32,
        FastEthernetT = 62i32,
        Isdn = 63i32,
        FastEthernetFx = 69i32,
        Wireless80211 = 71i32,
        AsymmetricDsl = 94i32,
        RateAdaptDsl = 95i32,
        SymmetricDsl = 96i32,
        VeryHighSpeedDsl = 97i32,
        IPOverAtm = 114i32,
        GigabitEthernet = 117i32,
        Tunnel = 131i32,
        MultiRateSymmetricDsl = 143i32,
        HighPerformanceSerialBus = 144i32,
        Wman = 237i32,
        Wwanpp = 243i32,
        Wwanpp2 = 244i32,
    }
}
