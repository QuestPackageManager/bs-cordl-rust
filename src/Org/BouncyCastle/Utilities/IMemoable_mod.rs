use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IMemoable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities", "IMemoable", feature = "Org+BouncyCastle+Utilities+IMemoable")]
    interface IMemoable, contract = IMemoable_Methods {
        methods {
            virtual(0) fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            virtual(1) fn Reset(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>);
        }
    }
}
