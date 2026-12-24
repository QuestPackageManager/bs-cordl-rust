use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsSRTPUtils")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsSRTPUtils", feature = "Org+BouncyCastle+Crypto+Tls+TlsSRTPUtils")]
    class TlsSRTPUtils: __il::Il2CppObject, contract = TlsSRTPUtils_Methods {
        methods {
            static fn AddUseSrtpExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>, useSRTPData: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::UseSrtpData>);
            static fn CreateUseSrtpExtension(useSrtpData: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::UseSrtpData>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetUseSrtpExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::UseSrtpData>;
            ctor fn New();
            static fn ReadUseSrtpExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::UseSrtpData>;
            inst fn _ctor() = ".ctor";
        }
    }
}
