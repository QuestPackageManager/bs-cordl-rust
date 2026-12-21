use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+CombinedHash")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "CombinedHash", feature = "Org+BouncyCastle+Crypto+Tls+CombinedHash")]
    class CombinedHash: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDigest,
            crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash,
        }
        fields {
            pub mContext: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>,
            pub mMd5: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub mSha1: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
        }
        methods {
            virtual(29) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            virtual(30) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(23) fn ForkPrfHash() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
            virtual(26) fn GetByteLength() -> i32;
            virtual(27) fn GetDigestSize() -> i32;
            virtual(24) fn GetFinalHash(hashAlgorithm: u8) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(18) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>);
            ctor fn New_0();
            ctor fn New_CombinedHash1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CombinedHash>);
            virtual(19) fn NotifyPrfDetermined() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>;
            virtual(31) fn Reset();
            virtual(21) fn SealHashAlgorithms();
            virtual(32) fn Ssl3Complete(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, ipad: __il::Gc<__il::Il2CppArray<u8>>, opad: __il::Gc<__il::Il2CppArray<u8>>, padLength: i32);
            virtual(22) fn StopTracking() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsHandshakeHash>;
            virtual(20) fn TrackHashAlgorithm(hashAlgorithm: u8);
            virtual(28) fn Update(input: u8);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_CombinedHash1(t: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CombinedHash>) = ".ctor";
            virtual(25) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
