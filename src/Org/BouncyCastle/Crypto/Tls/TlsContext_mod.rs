use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsContext")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsContext", feature = "Org+BouncyCastle+Crypto+Tls+TlsContext")]
    interface TlsContext, contract = TlsContext_Methods {
        methods {
            virtual(9) fn ExportKeyingMaterial(asciiLabel: __il::Gc<__il::Il2CppString>, context_value: __il::Gc<__il::Il2CppArray<u8>>, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn get_ClientVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(3) fn get_IsServer() -> bool;
            virtual(0) fn get_NonceRandomGenerator() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator>;
            virtual(6) fn get_ResumableSession() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSession>;
            virtual(1) fn get_SecureRandom() -> __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>;
            virtual(2) fn get_SecurityParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>;
            virtual(5) fn get_ServerVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(7) fn get_UserObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn set_UserObject(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
