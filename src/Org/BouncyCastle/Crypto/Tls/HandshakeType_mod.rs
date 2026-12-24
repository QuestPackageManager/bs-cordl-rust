use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+HandshakeType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "HandshakeType", feature = "Org+BouncyCastle+Crypto+Tls+HandshakeType")]
    class HandshakeType: __il::Il2CppObject, contract = HandshakeType_Methods {
        consts {
            certificate: u8 = 11u8;
            certificate_request: u8 = 13u8;
            certificate_status: u8 = 22u8;
            certificate_url: u8 = 21u8;
            certificate_verify: u8 = 15u8;
            client_hello: u8 = 1u8;
            client_key_exchange: u8 = 16u8;
            finished: u8 = 20u8;
            hello_request: u8 = 0u8;
            hello_verify_request: u8 = 3u8;
            server_hello: u8 = 2u8;
            server_hello_done: u8 = 14u8;
            server_key_exchange: u8 = 12u8;
            session_ticket: u8 = 4u8;
            supplemental_data: u8 = 23u8;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
