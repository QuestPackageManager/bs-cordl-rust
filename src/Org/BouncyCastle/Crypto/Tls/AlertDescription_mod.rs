use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AlertDescription")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AlertDescription", feature = "Org+BouncyCastle+Crypto+Tls+AlertDescription")]
    class AlertDescription: __il::Il2CppObject, contract = AlertDescription_Methods {
        consts {
            access_denied: u8 = 49u8;
            bad_certificate: u8 = 42u8;
            bad_certificate_hash_value: u8 = 114u8;
            bad_certificate_status_response: u8 = 113u8;
            bad_record_mac: u8 = 20u8;
            certificate_expired: u8 = 45u8;
            certificate_revoked: u8 = 44u8;
            certificate_unknown: u8 = 46u8;
            certificate_unobtainable: u8 = 111u8;
            close_notify: u8 = 0u8;
            decode_error: u8 = 50u8;
            decompression_failure: u8 = 30u8;
            decrypt_error: u8 = 51u8;
            decryption_failed: u8 = 21u8;
            export_restriction: u8 = 60u8;
            handshake_failure: u8 = 40u8;
            illegal_parameter: u8 = 47u8;
            inappropriate_fallback: u8 = 86u8;
            insufficient_security: u8 = 71u8;
            internal_error: u8 = 80u8;
            no_certificate: u8 = 41u8;
            no_renegotiation: u8 = 100u8;
            protocol_version: u8 = 70u8;
            record_overflow: u8 = 22u8;
            unexpected_message: u8 = 10u8;
            unknown_ca: u8 = 48u8;
            unknown_psk_identity: u8 = 115u8;
            unrecognized_name: u8 = 112u8;
            unsupported_certificate: u8 = 43u8;
            unsupported_extension: u8 = 110u8;
            user_canceled: u8 = 90u8;
        }
        methods {
            static fn GetName(alertDescription: u8) -> __il::Gc<__il::Il2CppString>;
            static fn GetText(alertDescription: u8) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
