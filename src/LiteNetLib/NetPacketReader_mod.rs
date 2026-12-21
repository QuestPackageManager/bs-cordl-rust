use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetPacketReader")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetPacketReader", feature = "LiteNetLib+NetPacketReader")]
    class NetPacketReader: crate::LiteNetLib::Utils::NetDataReader {
        fields {
            pub _packet: __il::Gc<crate::LiteNetLib::NetPacket>,
            pub _manager: __il::Gc<crate::LiteNetLib::NetManager>,
            pub _evt: __il::Gc<crate::LiteNetLib::NetEvent>,
        }
        methods {
            ctor fn New(manager: __il::Gc<crate::LiteNetLib::NetManager>, evt: __il::Gc<crate::LiteNetLib::NetEvent>);
            inst fn Recycle();
            inst fn RecycleInternal();
            inst fn SetSource(packet: __il::Gc<crate::LiteNetLib::NetPacket>);
            inst fn _ctor(manager: __il::Gc<crate::LiteNetLib::NetManager>, evt: __il::Gc<crate::LiteNetLib::NetEvent>) = ".ctor";
        }
    }
}
