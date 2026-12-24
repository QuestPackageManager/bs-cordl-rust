use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AbstractTlsPeer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AbstractTlsPeer", feature = "Org+BouncyCastle+Crypto+Tls+AbstractTlsPeer")]
    class AbstractTlsPeer: __il::Il2CppObject, contract = AbstractTlsPeer_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsPeer,
        }
        fields {
            pub mCloseHandle: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCloseable>,
        }
        methods {
            virtual(15) fn Cancel();
            abstract(22) fn GetCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>;
            abstract(21) fn GetCompression() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCompression>;
            virtual(17) fn GetHandshakeTimeoutMillis() -> i32;
            ctor fn New();
            virtual(23) fn NotifyAlertRaised(alertLevel: u8, alertDescription: u8, message: __il::Gc<__il::Il2CppString>, cause: __il::Gc<crate::System::Exception>);
            virtual(24) fn NotifyAlertReceived(alertLevel: u8, alertDescription: u8);
            virtual(16) fn NotifyCloseHandle(closeHandle: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCloseable>);
            virtual(25) fn NotifyHandshakeComplete();
            virtual(20) fn NotifySecureRenegotiation(secureRenegotiation: bool);
            virtual(18) fn RequiresExtendedMasterSecret() -> bool;
            virtual(19) fn ShouldUseGmtUnixTime() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
