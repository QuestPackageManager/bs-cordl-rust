use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsRsaUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsRsaUtilities", feature = "Org+BouncyCastle+Crypto+Tls+TlsRsaUtilities")]
    class TlsRsaUtilities: __il::Il2CppObject, contract = TlsRsaUtilities_Methods {
        methods {
            static fn GenerateEncryptedPreMasterSecret(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, rsaServerPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>, output: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            static fn SafeDecryptPreMasterSecret(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, rsaServerPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>, encryptedPreMasterSecret: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor() = ".ctor";
        }
    }
}
