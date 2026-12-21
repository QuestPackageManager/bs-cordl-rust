use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetPacketProcessor")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetPacketProcessor", feature = "LiteNetLib+Utils+NetPacketProcessor")]
    class NetPacketProcessor: __il::Il2CppObject {
        fields {
            pub _netSerializer: __il::Gc<crate::LiteNetLib::Utils::NetSerializer>,
            pub _callbacks: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u64, __il::Gc<crate::LiteNetLib::Utils::NetPacketProcessor_SubscribeDelegate>>>,
            pub _netDataWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>,
        }
        types {
            #[cfg(feature = "LiteNetLib+Utils+NetPacketProcessor+HashCache_1")]
            pub HashCache_1<T> = crate::LiteNetLib::Utils::NetPacketProcessor_HashCache_1<T>;
            #[cfg(feature = "LiteNetLib+Utils+NetPacketProcessor+SubscribeDelegate")]
            pub SubscribeDelegate = crate::LiteNetLib::Utils::NetPacketProcessor_SubscribeDelegate;
        }
        methods {
            virtual(5) fn GetCallbackFromData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> __il::Gc<crate::LiteNetLib::Utils::NetPacketProcessor_SubscribeDelegate>;
            virtual(4) fn GetHash<T>() -> u64;
            ctor fn New_0();
            ctor fn New_i32_1(maxStringLength: i32);
            inst fn ReadAllPackets_Il2CppObject1(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, userData: __il::Gc<__il::Il2CppObject>) = "ReadAllPackets";
            inst fn ReadAllPackets_NetDataReader0(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) = "ReadAllPackets";
            inst fn ReadPacket_Il2CppObject1(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, userData: __il::Gc<__il::Il2CppObject>) = "ReadPacket";
            inst fn ReadPacket_NetDataReader0(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) = "ReadPacket";
            inst fn RegisterNestedType_0<T>() = "RegisterNestedType";
            inst fn RegisterNestedType_Action_2_Func_2_1<T>(writeDelegate: __il::Gc<crate::System::Action_2<__il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, T>>, readDelegate: __il::Gc<crate::System::Func_2<__il::Gc<crate::LiteNetLib::Utils::NetDataReader>, T>>) = "RegisterNestedType";
            inst fn RegisterNestedType_Func_1_2<T>(constructor: __il::Gc<crate::System::Func_1<T>>) = "RegisterNestedType";
            inst fn RemoveSubscription<T>() -> bool;
            inst fn SendNetSerializable_NetManager1<T>(manager: __il::Gc<crate::LiteNetLib::NetManager>, packet: T, options: crate::LiteNetLib::DeliveryMethod) = "SendNetSerializable";
            inst fn SendNetSerializable_NetPeer0<T>(peer: __il::Gc<crate::LiteNetLib::NetPeer>, packet: T, options: crate::LiteNetLib::DeliveryMethod) = "SendNetSerializable";
            inst fn Send_NetManager1<T>(manager: __il::Gc<crate::LiteNetLib::NetManager>, packet: T, options: crate::LiteNetLib::DeliveryMethod) = "Send";
            inst fn Send_NetPeer0<T>(peer: __il::Gc<crate::LiteNetLib::NetPeer>, packet: T, options: crate::LiteNetLib::DeliveryMethod) = "Send";
            inst fn SubscribeNetSerializable_Action_1_3<T>(onReceive: __il::Gc<crate::System::Action_1<T>>) = "SubscribeNetSerializable";
            inst fn SubscribeNetSerializable_Action_1_Func_1_1<T>(onReceive: __il::Gc<crate::System::Action_1<T>>, packetConstructor: __il::Gc<crate::System::Func_1<T>>) = "SubscribeNetSerializable";
            inst fn SubscribeNetSerializable_Action_2_2<T, TUserData>(onReceive: __il::Gc<crate::System::Action_2<T, TUserData>>) = "SubscribeNetSerializable";
            inst fn SubscribeNetSerializable_Action_2_Func_1_0<T, TUserData>(onReceive: __il::Gc<crate::System::Action_2<T, TUserData>>, packetConstructor: __il::Gc<crate::System::Func_1<T>>) = "SubscribeNetSerializable";
            inst fn SubscribeReusable_Action_1_0<T>(onReceive: __il::Gc<crate::System::Action_1<T>>) = "SubscribeReusable";
            inst fn SubscribeReusable_Action_2_1<T, TUserData>(onReceive: __il::Gc<crate::System::Action_2<T, TUserData>>) = "SubscribeReusable";
            inst fn Subscribe_Action_1_0<T>(onReceive: __il::Gc<crate::System::Action_1<T>>, packetConstructor: __il::Gc<crate::System::Func_1<T>>) = "Subscribe";
            inst fn Subscribe_Action_2_1<T, TUserData>(onReceive: __il::Gc<crate::System::Action_2<T, TUserData>>, packetConstructor: __il::Gc<crate::System::Func_1<T>>) = "Subscribe";
            virtual(6) fn WriteHash<T>(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn WriteNetSerializable_NetDataWriter_T0<T>(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, packet: T) = "WriteNetSerializable";
            inst fn WriteNetSerializable_T1<T>(packet: T) -> __il::Gc<__il::Il2CppArray<u8>> = "WriteNetSerializable";
            inst fn Write_NetDataWriter_T0<T>(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, packet: T) = "Write";
            inst fn Write_T1<T>(packet: T) -> __il::Gc<__il::Il2CppArray<u8>> = "Write";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(maxStringLength: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetPacketProcessor+HashCache_1")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetPacketProcessor/HashCache`1", feature = "LiteNetLib+Utils+NetPacketProcessor+HashCache_1")]
    class NetPacketProcessor_HashCache_1<T>: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NetPacketProcessor+SubscribeDelegate")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NetPacketProcessor/SubscribeDelegate", feature = "LiteNetLib+Utils+NetPacketProcessor+SubscribeDelegate")]
    class NetPacketProcessor_SubscribeDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, userData: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, userData: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
