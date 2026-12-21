use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+Timeout")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "Timeout", feature = "Org+BouncyCastle+Crypto+Tls+Timeout")]
    class Timeout: __il::Il2CppObject {
        fields {
            pub durationMillis: i64,
            pub startMillis: i64,
        }
        methods {
            static fn ConstrainWaitMillis(waitMillis: i32, timeout: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Timeout>, currentTimeMillis: i64) -> i32;
            static fn ForWaitMillis_i32_0(waitMillis: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Timeout> = "ForWaitMillis";
            static fn ForWaitMillis_i64_1(waitMillis: i32, currentTimeMillis: i64) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Timeout> = "ForWaitMillis";
            static fn GetWaitMillis(timeout: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Timeout>, currentTimeMillis: i64) -> i32;
            static fn HasExpired(timeout: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Timeout>, currentTimeMillis: i64) -> bool;
            ctor fn New_i64_0(durationMillis: i64);
            ctor fn New_i64_1(durationMillis: i64, currentTimeMillis: i64);
            inst fn RemainingMillis(currentTimeMillis: i64) -> i64;
            inst fn _ctor_i64_0(durationMillis: i64) = ".ctor";
            inst fn _ctor_i64_1(durationMillis: i64, currentTimeMillis: i64) = ".ctor";
        }
    }
}
