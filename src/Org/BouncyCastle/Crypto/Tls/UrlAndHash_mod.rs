use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+UrlAndHash")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "UrlAndHash", feature = "Org+BouncyCastle+Crypto+Tls+UrlAndHash")]
    class UrlAndHash: __il::Il2CppObject {
        fields {
            pub mUrl: __il::Gc<__il::Il2CppString>,
            pub mSha1Hash: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(6) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New(url: __il::Gc<__il::Il2CppString>, sha1Hash: __il::Gc<__il::Il2CppArray<u8>>);
            static fn Parse(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::UrlAndHash>;
            inst fn _ctor(url: __il::Gc<__il::Il2CppString>, sha1Hash: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(5) fn get_Sha1Hash() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn get_Url() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
