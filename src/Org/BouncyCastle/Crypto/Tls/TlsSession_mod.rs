use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsSession")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsSession", feature = "Org+BouncyCastle+Crypto+Tls+TlsSession")]
    interface TlsSession, contract = TlsSession_Methods {
        methods {
            virtual(0) fn ExportSessionParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters>;
            virtual(2) fn Invalidate();
            virtual(3) fn get_IsResumable() -> bool;
            virtual(1) fn get_SessionID() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
