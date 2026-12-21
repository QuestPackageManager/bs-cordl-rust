use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetConstants")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetConstants", feature = "LiteNetLib+NetConstants")]
    class NetConstants: __il::Il2CppObject {
        consts {
            ChanneledHeaderSize: i32 = 4i32;
            DefaultWindowSize: i32 = 256i32;
            FragmentHeaderSize: i32 = 6i32;
            FragmentedHeaderTotalSize: i32 = 10i32;
            HalfMaxSequence: u16 = 16384u16;
            HeaderSize: i32 = 1i32;
            MaxConnectionNumber: u8 = 4u8;
            MaxSequence: u16 = 32768u16;
            MaxUdpHeaderSize: i32 = 68i32;
            PacketPoolSize: i32 = 1000i32;
            ProtocolId: i32 = 11i32;
            SocketBufferSize: i32 = 1048576i32;
            SocketTTL: i32 = 255i32;
        }
    }
}
