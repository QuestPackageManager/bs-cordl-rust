use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AbstractTlsContext")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AbstractTlsContext", feature = "Org+BouncyCastle+Crypto+Tls+AbstractTlsContext")]
    class AbstractTlsContext: __il::Il2CppObject, contract = AbstractTlsContext_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsContext,
        }
        fields {
            pub mNonceRandom: __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator>,
            pub mSecureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub mSecurityParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>,
            pub mClientVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>,
            pub mServerVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>,
            pub mSession: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSession>,
            pub mUserObject: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(26) fn ExportKeyingMaterial(asciiLabel: __il::Gc<__il::Il2CppString>, context_value: __il::Gc<__il::Il2CppArray<u8>>, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, securityParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>);
            static fn NextCounterValue() -> i64;
            virtual(19) fn SetClientVersion(clientVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>);
            virtual(23) fn SetResumableSession(session: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSession>);
            virtual(21) fn SetServerVersion(serverVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>);
            inst fn _ctor(secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, securityParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>) = ".ctor";
            virtual(18) fn get_ClientVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            abstract(17) fn get_IsServer() -> bool;
            virtual(14) fn get_NonceRandomGenerator() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::IRandomGenerator>;
            virtual(22) fn get_ResumableSession() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSession>;
            virtual(15) fn get_SecureRandom() -> __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>;
            virtual(16) fn get_SecurityParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SecurityParameters>;
            virtual(20) fn get_ServerVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(24) fn get_UserObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(25) fn set_UserObject(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
