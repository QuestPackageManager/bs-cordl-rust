use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RemoteProcedureCall_2")]
cordl_type! {
    #[il2cpp("", "RemoteProcedureCall`2", feature = "RemoteProcedureCall_2")]
    class RemoteProcedureCall_2<T0, T1>: crate::GlobalNamespace::RemoteProcedureCall {
        fields {
            pub _value0: __il::Gc<crate::GlobalNamespace::RemoteProcedureCall_TypeWrapper_1<T0>>,
            pub _value1: __il::Gc<crate::GlobalNamespace::RemoteProcedureCall_TypeWrapper_1<T1>>,
        }
        methods {
            virtual(9) fn DeserializeData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, protocolVersion: u32);
            inst fn Init(syncTime: i64, value0: T0, value1: T1) -> __il::Gc<crate::GlobalNamespace::IRemoteProcedureCall>;
            ctor fn New();
            virtual(10) fn Release();
            virtual(8) fn SerializeData(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, protocolVersion: u32);
            inst fn _ctor() = ".ctor";
            inst fn get_value0() -> T0;
            inst fn get_value1() -> T1;
        }
    }
}
