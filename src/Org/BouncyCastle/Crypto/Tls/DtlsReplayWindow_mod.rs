use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsReplayWindow")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsReplayWindow", feature = "Org+BouncyCastle+Crypto+Tls+DtlsReplayWindow")]
    class DtlsReplayWindow: __il::Il2CppObject {
        fields {
            pub mLatestConfirmedSeq: i64,
            pub mBitmap: i64,
        }
        consts {
            VALID_SEQ_MASK: i64 = 281474976710655i64;
            WINDOW_SIZE: i64 = 64i64;
        }
        methods {
            ctor fn New();
            inst fn ReportAuthenticated(seq: i64);
            inst fn Reset();
            inst fn ShouldDiscard(seq: i64) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
