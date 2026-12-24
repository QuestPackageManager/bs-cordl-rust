use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IRemoteProcedureCall")]
cordl_type! {
    #[il2cpp("", "IRemoteProcedureCall", feature = "IRemoteProcedureCall")]
    interface IRemoteProcedureCall, contract = IRemoteProcedureCall_Methods {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        methods {
            virtual(0) fn get_syncTime() -> i64;
        }
    }
}
