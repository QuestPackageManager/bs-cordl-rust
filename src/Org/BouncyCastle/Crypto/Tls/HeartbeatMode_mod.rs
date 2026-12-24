use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+HeartbeatMode")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "HeartbeatMode", feature = "Org+BouncyCastle+Crypto+Tls+HeartbeatMode")]
    class HeartbeatMode: __il::Il2CppObject, contract = HeartbeatMode_Methods {
        consts {
            peer_allowed_to_send: u8 = 1u8;
            peer_not_allowed_to_send: u8 = 2u8;
        }
        methods {
            static fn IsValid(heartbeatMode: u8) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
