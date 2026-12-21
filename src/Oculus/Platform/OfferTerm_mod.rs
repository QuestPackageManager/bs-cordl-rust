use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+OfferTerm")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "OfferTerm")]
    enum OfferTerm: i32 {
        ANNUAL = 6i32,
        BIANNUAL = 7i32,
        BIWEEKLY = 2i32,
        MONTHLY = 3i32,
        QUARTERLY = 4i32,
        SEMIANNUAL = 5i32,
        Unknown = 0i32,
        WEEKLY = 1i32,
    }
}
