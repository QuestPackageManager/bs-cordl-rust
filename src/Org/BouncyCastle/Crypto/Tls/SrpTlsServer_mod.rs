use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SrpTlsServer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SrpTlsServer", feature = "Org+BouncyCastle+Crypto+Tls+SrpTlsServer")]
    class SrpTlsServer: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsServer {
        fields {
            pub mSrpIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpIdentityManager>,
            pub mSrpIdentity: __il::Gc<__il::Il2CppArray<u8>>,
            pub mLoginParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpLoginParameters>,
        }
        methods {
            virtual(71) fn CreateSrpKeyExchange(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(47) fn GetCipherSuites() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(62) fn GetCredentials() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>;
            virtual(69) fn GetDsaSignerCredentials() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSignerCredentials>;
            virtual(64) fn GetKeyExchange() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(70) fn GetRsaSignerCredentials() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSignerCredentials>;
            virtual(58) fn GetSelectedCipherSuite() -> i32;
            ctor fn New_TlsCipherFactory_TlsSrpIdentityManager1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, srpIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpIdentityManager>);
            ctor fn New_TlsSrpIdentityManager0(srpIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpIdentityManager>);
            virtual(56) fn ProcessClientExtensions(clientExtensions: __il::Gc<crate::System::Collections::IDictionary>);
            inst fn _ctor_TlsCipherFactory_TlsSrpIdentityManager1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, srpIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpIdentityManager>) = ".ctor";
            inst fn _ctor_TlsSrpIdentityManager0(srpIdentityManager: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpIdentityManager>) = ".ctor";
        }
    }
}
