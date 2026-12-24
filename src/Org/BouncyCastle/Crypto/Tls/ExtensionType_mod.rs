use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ExtensionType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ExtensionType", feature = "Org+BouncyCastle+Crypto+Tls+ExtensionType")]
    class ExtensionType: __il::Il2CppObject, contract = ExtensionType_Methods {
        consts {
            application_layer_protocol_negotiation: i32 = 16i32;
            cached_info: i32 = 25i32;
            cert_type: i32 = 9i32;
            client_authz: i32 = 7i32;
            client_certificate_type: i32 = 19i32;
            client_certificate_url: i32 = 2i32;
            ec_point_formats: i32 = 11i32;
            elliptic_curves: i32 = 10i32;
            encrypt_then_mac: i32 = 22i32;
            extended_master_secret: i32 = 23i32;
            heartbeat: i32 = 15i32;
            max_fragment_length: i32 = 1i32;
            padding: i32 = 21i32;
            renegotiation_info: i32 = 65281i32;
            server_authz: i32 = 8i32;
            server_certificate_type: i32 = 20i32;
            server_name: i32 = 0i32;
            session_ticket: i32 = 35i32;
            signature_algorithms: i32 = 13i32;
            signed_certificate_timestamp: i32 = 18i32;
            srp: i32 = 12i32;
            status_request: i32 = 5i32;
            status_request_v2: i32 = 17i32;
            supported_groups: i32 = 10i32;
            truncated_hmac: i32 = 4i32;
            trusted_ca_keys: i32 = 3i32;
            use_srtp: i32 = 14i32;
            user_mapping: i32 = 6i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
