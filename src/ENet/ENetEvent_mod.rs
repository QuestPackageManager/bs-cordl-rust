use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+ENetEvent")]
cordl_type! {
    #[il2cpp("ENet", "ENetEvent", feature = "ENet+ENetEvent")]
    struct ENetEvent {
        fields {
            pub _cordl_type: crate::ENet::EventType,
            pub peer: crate::System::IntPtr,
            pub channelID: u8,
            pub data: u32,
            pub packet: crate::System::IntPtr,
        }
    }
}
