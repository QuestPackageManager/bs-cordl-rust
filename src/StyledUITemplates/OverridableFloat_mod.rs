use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StyledUITemplates+OverridableFloat")]
cordl_type! {
    #[il2cpp("StyledUITemplates", "OverridableFloat", feature = "StyledUITemplates+OverridableFloat")]
    class OverridableFloat: crate::StyledUITemplates::OverridableData_1<f32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
