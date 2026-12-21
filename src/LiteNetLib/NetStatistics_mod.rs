use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetStatistics")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetStatistics", feature = "LiteNetLib+NetStatistics")]
    class NetStatistics: __il::Il2CppObject {
        fields {
            pub _packetsSent: i64,
            pub _packetsReceived: i64,
            pub _bytesSent: i64,
            pub _bytesReceived: i64,
            pub _packetLoss: i64,
        }
        methods {
            inst fn AddBytesReceived(bytesReceived: i64);
            inst fn AddBytesSent(bytesSent: i64);
            inst fn AddPacketLoss(packetLoss: i64);
            inst fn IncrementPacketLoss();
            inst fn IncrementPacketsReceived();
            inst fn IncrementPacketsSent();
            ctor fn New();
            inst fn Reset();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_BytesReceived() -> i64;
            inst fn get_BytesSent() -> i64;
            inst fn get_PacketLoss() -> i64;
            inst fn get_PacketLossPercent() -> i64;
            inst fn get_PacketsReceived() -> i64;
            inst fn get_PacketsSent() -> i64;
        }
    }
}
