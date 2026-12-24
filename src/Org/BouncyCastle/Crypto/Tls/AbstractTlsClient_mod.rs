use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AbstractTlsClient")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AbstractTlsClient", feature = "Org+BouncyCastle+Crypto+Tls+AbstractTlsClient")]
    class AbstractTlsClient: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsPeer, contract = AbstractTlsClient_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsClient,
            crate::Org::BouncyCastle::Crypto::Tls::TlsPeer,
        }
        fields {
            pub mCipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>,
            pub mContext: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsClientContext>,
            pub mSupportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>,
            pub mNamedCurves: __il::Gc<__il::Il2CppArray<i32>>,
            pub mClientECPointFormats: __il::Gc<__il::Il2CppArray<u8>>,
            pub mServerECPointFormats: __il::Gc<__il::Il2CppArray<u8>>,
            pub mSelectedCipherSuite: i32,
            pub mSelectedCompressionMethod: i16,
        }
        methods {
            virtual(44) fn AllowUnexpectedServerExtension(extensionType: i32, extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            virtual(45) fn CheckForUnexpectedServerExtension(serverExtensions: __il::Gc<crate::System::Collections::IDictionary>, extensionType: i32);
            abstract(62) fn GetAuthentication() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsAuthentication>;
            virtual(22) fn GetCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>;
            abstract(54) fn GetCipherSuites() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(51) fn GetClientExtensions() -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(63) fn GetClientSupplementalData() -> __il::Gc<crate::System::Collections::IList>;
            virtual(21) fn GetCompression() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCompression>;
            virtual(55) fn GetCompressionMethods() -> __il::Gc<__il::Il2CppArray<u8>>;
            abstract(61) fn GetKeyExchange() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(47) fn GetSessionToResume() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSession>;
            virtual(46) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsClientContext>);
            ctor fn New_0();
            ctor fn New_TlsCipherFactory1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>);
            virtual(64) fn NotifyNewSessionTicket(newSessionTicket: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::NewSessionTicket>);
            virtual(57) fn NotifySelectedCipherSuite(selectedCipherSuite: i32);
            virtual(58) fn NotifySelectedCompressionMethod(selectedCompressionMethod: u8);
            virtual(53) fn NotifyServerVersion(serverVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>);
            virtual(56) fn NotifySessionID(sessionID: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(59) fn ProcessServerExtensions(serverExtensions: __il::Gc<crate::System::Collections::IDictionary>);
            virtual(60) fn ProcessServerSupplementalData(serverSupplementalData: __il::Gc<crate::System::Collections::IList>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_TlsCipherFactory1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>) = ".ctor";
            virtual(48) fn get_ClientHelloRecordLayerVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(49) fn get_ClientVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(50) fn get_IsFallback() -> bool;
            virtual(52) fn get_MinimumVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
        }
    }
}
