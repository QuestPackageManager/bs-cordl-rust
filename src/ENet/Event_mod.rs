use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+Event")]
cordl_type! {
    #[il2cpp("ENet", "Event", feature = "ENet+Event")]
    struct Event {
        fields {
            pub nativeEvent: crate::ENet::ENetEvent,
        }
        methods {
            inst fn _ctor(event: crate::ENet::ENetEvent) = ".ctor";
            inst fn get_ChannelID() -> u8;
            inst fn get_Data() -> u32;
            inst fn get_NativeData() -> crate::ENet::ENetEvent;
            inst fn get_Packet() -> crate::ENet::Packet;
            inst fn get_Peer() -> crate::ENet::Peer;
            inst fn get_Type() -> crate::ENet::EventType;
            inst fn set_NativeData(value: crate::ENet::ENetEvent);
        }
    }
}
