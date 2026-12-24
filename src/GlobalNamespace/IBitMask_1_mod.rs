use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBitMask_1")]
cordl_type! {
    #[il2cpp("", "IBitMask`1", feature = "IBitMask_1")]
    interface IBitMask_1<T>, contract = IBitMask_1_Methods {
        implements {
            crate::System::IEquatable_1<T>,
        }
        methods {
            virtual(2) fn GetBits(offset: i32, count: i32) -> u64;
            virtual(1) fn SetBits(offset: i32, bits: u64) -> T;
            virtual(0) fn get_bitCount() -> i32;
        }
    }
}
