use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsFatalAlertReceived")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsFatalAlertReceived", feature = "Org+BouncyCastle+Crypto+Tls+TlsFatalAlertReceived")]
    class TlsFatalAlertReceived: crate::Org::BouncyCastle::Crypto::Tls::TlsException, fields_at = 0x8c {
        fields {
            pub alertDescription: u8,
        }
        methods {
            ctor fn New(alertDescription: u8);
            inst fn _ctor(alertDescription: u8) = ".ctor";
            virtual(12) fn get_AlertDescription() -> u8;
        }
    }
}
