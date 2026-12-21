use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+MaskingTypes")]
cordl_type! {
    #[il2cpp("TMPro", "MaskingTypes")]
    enum MaskingTypes: i32 {
        MaskHard = 1i32,
        MaskOff = 0i32,
        MaskSoft = 2i32,
    }
}
