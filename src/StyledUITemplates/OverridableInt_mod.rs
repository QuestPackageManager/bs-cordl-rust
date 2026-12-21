use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StyledUITemplates+OverridableInt")]
cordl_type! {
    #[il2cpp("StyledUITemplates", "OverridableInt", feature = "StyledUITemplates+OverridableInt")]
    class OverridableInt: crate::StyledUITemplates::OverridableData_1<i32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
