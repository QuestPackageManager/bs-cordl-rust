use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BoolParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BoolParameter", feature = "UnityEngine+Rendering+BoolParameter")]
    class BoolParameter: crate::UnityEngine::Rendering::VolumeParameter_1<bool>, fields_at = 0x14 {
        fields {
            pub displayType: crate::UnityEngine::Rendering::BoolParameter_DisplayType,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+BoolParameter+DisplayType")]
            pub DisplayType = crate::UnityEngine::Rendering::BoolParameter_DisplayType;
        }
        methods {
            ctor fn New_BoolParameter_DisplayType__cordl_bool1(value: bool, displayType: crate::UnityEngine::Rendering::BoolParameter_DisplayType, overrideState: bool);
            ctor fn New__cordl_bool0(value: bool, overrideState: bool);
            inst fn _ctor_BoolParameter_DisplayType__cordl_bool1(value: bool, displayType: crate::UnityEngine::Rendering::BoolParameter_DisplayType, overrideState: bool) = ".ctor";
            inst fn _ctor__cordl_bool0(value: bool, overrideState: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BoolParameter+DisplayType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BoolParameter/DisplayType")]
    enum BoolParameter_DisplayType: i32 {
        Checkbox = 0i32,
        EnumPopup = 1i32,
    }
}
