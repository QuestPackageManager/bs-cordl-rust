use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+HeartbeatMessageType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "HeartbeatMessageType", feature = "Org+BouncyCastle+Crypto+Tls+HeartbeatMessageType")]
    class HeartbeatMessageType: __il::Il2CppObject, contract = HeartbeatMessageType_Methods {
        consts {
            heartbeat_request: u8 = 1u8;
            heartbeat_response: u8 = 2u8;
        }
        methods {
            static fn IsValid(heartbeatMessageType: u8) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
