use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StyledUITemplates+OverridableBool")]
cordl_type! {
    #[il2cpp("StyledUITemplates", "OverridableBool", feature = "StyledUITemplates+OverridableBool")]
    class OverridableBool: crate::StyledUITemplates::OverridableData_1<bool> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
