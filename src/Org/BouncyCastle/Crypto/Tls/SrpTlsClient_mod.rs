use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SrpTlsClient")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SrpTlsClient", feature = "Org+BouncyCastle+Crypto+Tls+SrpTlsClient")]
    class SrpTlsClient: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsClient {
        fields {
            pub mGroupVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpGroupVerifier>,
            pub mIdentity: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPassword: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(66) fn CreateSrpKeyExchange(keyExchange: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(62) fn GetAuthentication() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsAuthentication>;
            virtual(54) fn GetCipherSuites() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(51) fn GetClientExtensions() -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(61) fn GetKeyExchange() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            ctor fn New_Il2CppArray_Il2CppArray0(identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_TlsCipherFactory_Il2CppArray_Il2CppArray1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_TlsCipherFactory_TlsSrpGroupVerifier_Il2CppArray_Il2CppArray2(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, groupVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpGroupVerifier>, identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(59) fn ProcessServerExtensions(serverExtensions: __il::Gc<crate::System::Collections::IDictionary>);
            inst fn _ctor_Il2CppArray_Il2CppArray0(identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_TlsCipherFactory_Il2CppArray_Il2CppArray1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_TlsCipherFactory_TlsSrpGroupVerifier_Il2CppArray_Il2CppArray2(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>, groupVerifier: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsSrpGroupVerifier>, identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(65) fn get_RequireSrpServerExtension() -> bool;
        }
    }
}
