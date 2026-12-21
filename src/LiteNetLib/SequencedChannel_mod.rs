use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+SequencedChannel")]
cordl_type! {
    #[il2cpp("LiteNetLib", "SequencedChannel", feature = "LiteNetLib+SequencedChannel")]
    class SequencedChannel: crate::LiteNetLib::BaseChannel {
        fields {
            pub _localSequence: i32,
            pub _remoteSequence: u16,
            pub _reliable: bool,
            pub _lastPacket: __il::Gc<crate::LiteNetLib::NetPacket>,
            pub _ackPacket: __il::Gc<crate::LiteNetLib::NetPacket>,
            pub _mustSendAck: bool,
            pub _id: u8,
            pub _lastPacketSendTime: i64,
        }
        methods {
            ctor fn New(peer: __il::Gc<crate::LiteNetLib::NetPeer>, reliable: bool, id: u8);
            virtual(5) fn ProcessPacket(packet: __il::Gc<crate::LiteNetLib::NetPacket>) -> bool;
            virtual(4) fn SendNextPackets();
            inst fn _ctor(peer: __il::Gc<crate::LiteNetLib::NetPeer>, reliable: bool, id: u8) = ".ctor";
        }
    }
}
