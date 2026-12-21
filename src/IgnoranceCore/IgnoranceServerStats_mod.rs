use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceServerStats")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceServerStats", feature = "IgnoranceCore+IgnoranceServerStats")]
    struct IgnoranceServerStats {
        fields {
            pub BytesReceived: u64,
            pub BytesSent: u64,
            pub PacketsReceived: u64,
            pub PacketsSent: u64,
            pub PeersCount: u64,
            pub PeerStats: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, crate::IgnoranceCore::IgnoranceClientStats>>,
        }
    }
}
