use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsFatalAlert")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsFatalAlert", feature = "Org+BouncyCastle+Crypto+Tls+TlsFatalAlert")]
    class TlsFatalAlert: crate::Org::BouncyCastle::Crypto::Tls::TlsException, fields_at = 0x8c {
        fields {
            pub alertDescription: u8,
        }
        methods {
            ctor fn New_Exception1(alertDescription: u8, alertCause: __il::Gc<crate::System::Exception>);
            ctor fn New_u8_0(alertDescription: u8);
            inst fn _ctor_Exception1(alertDescription: u8, alertCause: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_u8_0(alertDescription: u8) = ".ctor";
            virtual(12) fn get_AlertDescription() -> u8;
        }
    }
}
