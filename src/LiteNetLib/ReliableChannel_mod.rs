use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+ReliableChannel")]
cordl_type! {
    #[il2cpp("LiteNetLib", "ReliableChannel", feature = "LiteNetLib+ReliableChannel")]
    class ReliableChannel: crate::LiteNetLib::BaseChannel {
        fields {
            pub _outgoingAcks: __il::Gc<crate::LiteNetLib::NetPacket>,
            pub _pendingPackets: __il::Gc<__il::Il2CppArray<crate::LiteNetLib::ReliableChannel_PendingPacket>>,
            pub _receivedPackets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::LiteNetLib::NetPacket>>>,
            pub _earlyReceived: __il::Gc<__il::Il2CppArray<bool>>,
            pub _localSeqence: i32,
            pub _remoteSequence: i32,
            pub _localWindowStart: i32,
            pub _remoteWindowStart: i32,
            pub _mustSendAcks: bool,
            pub _deliveryMethod: crate::LiteNetLib::DeliveryMethod,
            pub _ordered: bool,
            pub _windowSize: i32,
            pub _id: u8,
        }
        consts {
            BitsInByte: i32 = 8i32;
        }
        types {
            #[cfg(feature = "LiteNetLib+ReliableChannel+PendingPacket")]
            pub PendingPacket = crate::LiteNetLib::ReliableChannel_PendingPacket;
        }
        methods {
            ctor fn New(peer: __il::Gc<crate::LiteNetLib::NetPeer>, ordered: bool, id: u8);
            inst fn ProcessAck(packet: __il::Gc<crate::LiteNetLib::NetPacket>);
            virtual(5) fn ProcessPacket(packet: __il::Gc<crate::LiteNetLib::NetPacket>) -> bool;
            virtual(4) fn SendNextPackets();
            inst fn _ctor(peer: __il::Gc<crate::LiteNetLib::NetPeer>, ordered: bool, id: u8) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+ReliableChannel+PendingPacket")]
cordl_type! {
    #[il2cpp("LiteNetLib", "ReliableChannel/PendingPacket", feature = "LiteNetLib+ReliableChannel+PendingPacket")]
    struct ReliableChannel_PendingPacket {
        fields {
            pub _packet: __il::Gc<crate::LiteNetLib::NetPacket>,
            pub _timeStamp: i64,
            pub _isSent: bool,
        }
        methods {
            inst fn Clear(peer: __il::Gc<crate::LiteNetLib::NetPeer>) -> bool;
            inst fn Init(packet: __il::Gc<crate::LiteNetLib::NetPacket>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TrySend(currentTime: i64, peer: __il::Gc<crate::LiteNetLib::NetPeer>);
        }
    }
}
