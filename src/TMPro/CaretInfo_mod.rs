use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+CaretInfo")]
cordl_type! {
    #[il2cpp("TMPro", "CaretInfo", feature = "TMPro+CaretInfo")]
    struct CaretInfo {
        fields {
            pub index: i32,
            pub position: crate::TMPro::CaretPosition,
        }
        methods {
            inst fn _ctor(index: i32, position: crate::TMPro::CaretPosition) = ".ctor";
        }
    }
}
