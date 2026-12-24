use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+BaseChannel")]
cordl_type! {
    #[il2cpp("LiteNetLib", "BaseChannel", feature = "LiteNetLib+BaseChannel")]
    class BaseChannel: __il::Il2CppObject, contract = BaseChannel_Methods {
        fields {
            pub Next: __il::Gc<crate::LiteNetLib::BaseChannel>,
            pub Peer: __il::Gc<crate::LiteNetLib::NetPeer>,
            pub OutgoingQueue: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::LiteNetLib::NetPacket>>>,
        }
        methods {
            inst fn AddToQueue(packet: __il::Gc<crate::LiteNetLib::NetPacket>);
            ctor fn New(peer: __il::Gc<crate::LiteNetLib::NetPeer>);
            abstract(5) fn ProcessPacket(packet: __il::Gc<crate::LiteNetLib::NetPacket>) -> bool;
            abstract(4) fn SendNextPackets();
            inst fn _ctor(peer: __il::Gc<crate::LiteNetLib::NetPeer>) = ".ctor";
            inst fn get_PacketsInQueue() -> i32;
        }
    }
}
