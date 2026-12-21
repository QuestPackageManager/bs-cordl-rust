use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceOutgoingPacket")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceOutgoingPacket", feature = "IgnoranceCore+IgnoranceOutgoingPacket")]
    struct IgnoranceOutgoingPacket {
        fields {
            pub Channel: u8,
            pub NativePeerId: u32,
            pub Payload: crate::ENet::Packet,
        }
    }
}
