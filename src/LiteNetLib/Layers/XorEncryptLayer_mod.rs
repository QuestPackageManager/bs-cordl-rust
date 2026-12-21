use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Layers+XorEncryptLayer")]
cordl_type! {
    #[il2cpp("LiteNetLib.Layers", "XorEncryptLayer", feature = "LiteNetLib+Layers+XorEncryptLayer")]
    class XorEncryptLayer: crate::LiteNetLib::Layers::PacketLayerBase {
        fields {
            pub _byteKey: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString2(key: __il::Gc<__il::Il2CppString>);
            virtual(4) fn ProcessInboundPacket(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>);
            virtual(5) fn ProcessOutBoundPacket(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>);
            inst fn SetKey_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<u8>>) = "SetKey";
            inst fn SetKey_Il2CppString0(key: __il::Gc<__il::Il2CppString>) = "SetKey";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(key: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString2(key: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
