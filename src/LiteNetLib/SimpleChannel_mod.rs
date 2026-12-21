use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+SimpleChannel")]
cordl_type! {
    #[il2cpp("LiteNetLib", "SimpleChannel", feature = "LiteNetLib+SimpleChannel")]
    class SimpleChannel: crate::LiteNetLib::BaseChannel {
        methods {
            ctor fn New(peer: __il::Gc<crate::LiteNetLib::NetPeer>);
            virtual(5) fn ProcessPacket(packet: __il::Gc<crate::LiteNetLib::NetPacket>) -> bool;
            virtual(4) fn SendNextPackets();
            inst fn _ctor(peer: __il::Gc<crate::LiteNetLib::NetPeer>) = ".ctor";
        }
    }
}
