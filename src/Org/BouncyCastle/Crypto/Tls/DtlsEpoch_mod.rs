use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DtlsEpoch")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DtlsEpoch", feature = "Org+BouncyCastle+Crypto+Tls+DtlsEpoch")]
    class DtlsEpoch: __il::Il2CppObject {
        fields {
            pub mReplayWindow: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsReplayWindow>,
            pub mEpoch: i32,
            pub mCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>,
            pub mSequenceNumber: i64,
        }
        methods {
            inst fn AllocateSequenceNumber() -> i64;
            ctor fn New(epoch: i32, cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>);
            inst fn _ctor(epoch: i32, cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>) = ".ctor";
            inst fn get_Cipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>;
            inst fn get_Epoch() -> i32;
            inst fn get_ReplayWindow() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::DtlsReplayWindow>;
            inst fn get_SequenceNumber() -> i64;
        }
    }
}
