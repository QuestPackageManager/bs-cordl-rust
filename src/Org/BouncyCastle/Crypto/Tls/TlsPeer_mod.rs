use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsPeer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsPeer", feature = "Org+BouncyCastle+Crypto+Tls+TlsPeer")]
    interface TlsPeer, contract = TlsPeer_Methods {
        methods {
            virtual(1) fn Cancel();
            virtual(7) fn GetCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>;
            virtual(6) fn GetCompression() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCompression>;
            virtual(2) fn GetHandshakeTimeoutMillis() -> i32;
            virtual(8) fn NotifyAlertRaised(alertLevel: u8, alertDescription: u8, message: __il::Gc<__il::Il2CppString>, cause: __il::Gc<crate::System::Exception>);
            virtual(9) fn NotifyAlertReceived(alertLevel: u8, alertDescription: u8);
            virtual(0) fn NotifyCloseHandle(closehandle: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCloseable>);
            virtual(10) fn NotifyHandshakeComplete();
            virtual(5) fn NotifySecureRenegotiation(secureRenegotiation: bool);
            virtual(3) fn RequiresExtendedMasterSecret() -> bool;
            virtual(4) fn ShouldUseGmtUnixTime() -> bool;
        }
    }
}
