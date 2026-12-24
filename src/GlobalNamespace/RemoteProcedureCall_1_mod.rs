use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RemoteProcedureCall_1")]
cordl_type! {
    #[il2cpp("", "RemoteProcedureCall`1", feature = "RemoteProcedureCall_1")]
    class RemoteProcedureCall_1<T0>: crate::GlobalNamespace::RemoteProcedureCall, contract = RemoteProcedureCall_1_Methods {
        fields {
            pub _value0: __il::Gc<crate::GlobalNamespace::RemoteProcedureCall_TypeWrapper_1<T0>>,
        }
        methods {
            virtual(9) fn DeserializeData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, protocolVersion: u32);
            inst fn Init(syncTime: i64, value0: T0) -> __il::Gc<crate::GlobalNamespace::IRemoteProcedureCall>;
            ctor fn New();
            virtual(10) fn Release();
            virtual(8) fn SerializeData(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, protocolVersion: u32);
            inst fn _ctor() = ".ctor";
            inst fn get_value0() -> T0;
        }
    }
}
