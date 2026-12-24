use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DatagramTransport")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DatagramTransport", feature = "Org+BouncyCastle+Crypto+Tls+DatagramTransport")]
    interface DatagramTransport, contract = DatagramTransport_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCloseable,
        }
        methods {
            virtual(0) fn GetReceiveLimit() -> i32;
            virtual(1) fn GetSendLimit() -> i32;
            virtual(2) fn Receive(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32, waitMillis: i32) -> i32;
            virtual(3) fn Send(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
        }
    }
}
