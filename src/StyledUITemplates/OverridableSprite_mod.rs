use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StyledUITemplates+OverridableSprite")]
cordl_type! {
    #[il2cpp("StyledUITemplates", "OverridableSprite", feature = "StyledUITemplates+OverridableSprite")]
    class OverridableSprite: crate::StyledUITemplates::OverridableData_1<__il::Gc<crate::UnityEngine::Sprite>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
