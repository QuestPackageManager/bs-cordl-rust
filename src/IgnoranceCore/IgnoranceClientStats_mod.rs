use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceClientStats")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceClientStats", feature = "IgnoranceCore+IgnoranceClientStats")]
    struct IgnoranceClientStats {
        fields {
            pub RTT: u32,
            pub BytesReceived: u64,
            pub BytesSent: u64,
            pub PacketsReceived: u64,
            pub PacketsSent: u64,
            pub PacketsLost: u64,
        }
    }
}
