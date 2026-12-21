use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+CertificateUrl")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "CertificateUrl", feature = "Org+BouncyCastle+Crypto+Tls+CertificateUrl")]
    class CertificateUrl: __il::Il2CppObject {
        fields {
            pub mType: u8,
            pub mUrlAndHashList: __il::Gc<crate::System::Collections::IList>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+CertificateUrl+ListBuffer16")]
            pub ListBuffer16 = crate::Org::BouncyCastle::Crypto::Tls::CertificateUrl_ListBuffer16;
        }
        methods {
            virtual(6) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New(_cordl_type: u8, urlAndHashList: __il::Gc<crate::System::Collections::IList>);
            inst fn _ctor(_cordl_type: u8, urlAndHashList: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            virtual(4) fn get_Type() -> u8;
            virtual(5) fn get_UrlAndHashList() -> __il::Gc<crate::System::Collections::IList>;
            static fn parse(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateUrl>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+CertificateUrl+ListBuffer16")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "CertificateUrl/ListBuffer16", feature = "Org+BouncyCastle+Crypto+Tls+CertificateUrl+ListBuffer16")]
    class CertificateUrl_ListBuffer16: crate::System::IO::MemoryStream {
        methods {
            inst fn EncodeTo(output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
