use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsSessionImpl")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsSessionImpl", feature = "Org+BouncyCastle+Crypto+Tls+TlsSessionImpl")]
    class TlsSessionImpl: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsSession,
        }
        fields {
            pub mSessionID: __il::Gc<__il::Il2CppArray<u8>>,
            pub mSessionParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters>,
            pub mResumable: bool,
        }
        methods {
            virtual(8) fn ExportSessionParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters>;
            virtual(10) fn Invalidate();
            ctor fn New(sessionID: __il::Gc<__il::Il2CppArray<u8>>, sessionParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters>);
            inst fn _ctor(sessionID: __il::Gc<__il::Il2CppArray<u8>>, sessionParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters>) = ".ctor";
            virtual(11) fn get_IsResumable() -> bool;
            virtual(9) fn get_SessionID() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
