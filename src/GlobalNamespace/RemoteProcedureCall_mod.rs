use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RemoteProcedureCall")]
cordl_type! {
    #[il2cpp("", "RemoteProcedureCall", feature = "RemoteProcedureCall")]
    class RemoteProcedureCall: __il::Il2CppObject, contract = RemoteProcedureCall_Methods {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::GlobalNamespace::IRemoteProcedureCall,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub _syncTime_k__BackingField: i64,
        }
        types {
            #[cfg(feature = "RemoteProcedureCall+TypeWrapper_1")]
            pub TypeWrapper_1<T> = crate::GlobalNamespace::RemoteProcedureCall_TypeWrapper_1<T>;
        }
        methods {
            virtual(9) fn DeserializeData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, protocolVersion: u32);
            inst fn Init(syncTime: i64) -> __il::Gc<crate::GlobalNamespace::IRemoteProcedureCall>;
            inst fn LiteNetLib_Utils_INetSerializable_Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) = "LiteNetLib.Utils.INetSerializable.Deserialize";
            inst fn LiteNetLib_Utils_INetSerializable_Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>) = "LiteNetLib.Utils.INetSerializable.Serialize";
            ctor fn New();
            virtual(10) fn Release();
            virtual(8) fn SerializeData(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, protocolVersion: u32);
            inst fn _ctor() = ".ctor";
            inst fn get_syncTime() -> i64;
            inst fn set_syncTime(value: i64);
        }
    }
}
#[cfg(feature = "cordl_class_RemoteProcedureCall+TypeWrapper_1")]
cordl_type! {
    #[il2cpp("", "RemoteProcedureCall/TypeWrapper`1", feature = "RemoteProcedureCall+TypeWrapper_1")]
    class RemoteProcedureCall_TypeWrapper_1<T>: __il::Il2CppObject {
        fields {
            pub _v: T,
        }
        methods {
            inst fn Clear();
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn Set(v: T);
            inst fn _ctor() = ".ctor";
            inst fn get_hasValue() -> bool;
            inst fn get_value() -> T;
        }
    }
}
