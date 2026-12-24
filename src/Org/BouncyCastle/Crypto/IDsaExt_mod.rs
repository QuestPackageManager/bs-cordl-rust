use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IDsaExt")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IDsaExt", feature = "Org+BouncyCastle+Crypto+IDsaExt")]
    interface IDsaExt, contract = IDsaExt_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::IDsa,
        }
        methods {
            virtual(0) fn get_Order() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
