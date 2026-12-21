use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceIncomingPacket")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceIncomingPacket", feature = "IgnoranceCore+IgnoranceIncomingPacket")]
    struct IgnoranceIncomingPacket {
        fields {
            pub Channel: u8,
            pub NativePeerId: u32,
            pub Payload: crate::ENet::Packet,
        }
    }
}
