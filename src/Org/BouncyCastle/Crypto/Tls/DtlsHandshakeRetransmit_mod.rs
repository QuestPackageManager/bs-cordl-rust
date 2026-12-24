use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsHandshakeRetransmit")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsHandshakeRetransmit", feature = "Org+BouncyCastle+Crypto+Tls+DtlsHandshakeRetransmit")]
    interface DtlsHandshakeRetransmit, contract = DtlsHandshakeRetransmit_Methods {
        methods {
            virtual(0) fn ReceivedHandshakeRecord(epoch: i32, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
        }
    }
}
