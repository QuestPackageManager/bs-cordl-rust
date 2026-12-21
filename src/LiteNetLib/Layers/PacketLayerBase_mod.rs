use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Layers+PacketLayerBase")]
cordl_type! {
    #[il2cpp("LiteNetLib.Layers", "PacketLayerBase", feature = "LiteNetLib+Layers+PacketLayerBase")]
    class PacketLayerBase: __il::Il2CppObject {
        fields {
            pub ExtraPacketSizeForLayer: i32,
        }
        methods {
            ctor fn New(extraPacketSizeForLayer: i32);
            virtual(4) fn ProcessInboundPacket(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>);
            virtual(5) fn ProcessOutBoundPacket(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>);
            inst fn _ctor(extraPacketSizeForLayer: i32) = ".ctor";
        }
    }
}
