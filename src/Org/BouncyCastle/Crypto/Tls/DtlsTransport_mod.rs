use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsTransport")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsTransport", feature = "Org+BouncyCastle+Crypto+Tls+DtlsTransport")]
    class DtlsTransport: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::DatagramTransport,
            crate::Org::BouncyCastle::Crypto::Tls::TlsCloseable,
        }
        fields {
            pub mRecordLayer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsRecordLayer>,
        }
        methods {
            virtual(13) fn Close();
            virtual(9) fn GetReceiveLimit() -> i32;
            virtual(10) fn GetSendLimit() -> i32;
            ctor fn New(recordLayer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsRecordLayer>);
            virtual(11) fn Receive(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32, waitMillis: i32) -> i32;
            virtual(12) fn Send(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            inst fn _ctor(recordLayer: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsRecordLayer>) = ".ctor";
        }
    }
}
