use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IJumpOffsetYProvider")]
cordl_type! {
    #[il2cpp("", "IJumpOffsetYProvider", feature = "IJumpOffsetYProvider")]
    interface IJumpOffsetYProvider, contract = IJumpOffsetYProvider_Methods {
        methods {
            virtual(0) fn get_jumpOffsetY() -> f32;
        }
    }
}
