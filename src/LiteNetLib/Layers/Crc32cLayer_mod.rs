use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Layers+Crc32cLayer")]
cordl_type! {
    #[il2cpp("LiteNetLib.Layers", "Crc32cLayer", feature = "LiteNetLib+Layers+Crc32cLayer")]
    class Crc32cLayer: crate::LiteNetLib::Layers::PacketLayerBase {
        methods {
            ctor fn New();
            virtual(4) fn ProcessInboundPacket(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>);
            virtual(5) fn ProcessOutBoundPacket(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>);
            inst fn _ctor() = ".ctor";
        }
    }
}
