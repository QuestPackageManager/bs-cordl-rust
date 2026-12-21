use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimeFieldAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimeFieldAttribute", feature = "UnityEngine+Timeline+TimeFieldAttribute")]
    class TimeFieldAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub _useEditMode_k__BackingField: crate::UnityEngine::Timeline::TimeFieldAttribute_UseEditMode,
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+TimeFieldAttribute+UseEditMode")]
            pub UseEditMode = crate::UnityEngine::Timeline::TimeFieldAttribute_UseEditMode;
        }
        methods {
            ctor fn New(useEditMode: crate::UnityEngine::Timeline::TimeFieldAttribute_UseEditMode);
            inst fn _ctor(useEditMode: crate::UnityEngine::Timeline::TimeFieldAttribute_UseEditMode) = ".ctor";
            inst fn get_useEditMode() -> crate::UnityEngine::Timeline::TimeFieldAttribute_UseEditMode;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimeFieldAttribute+UseEditMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimeFieldAttribute/UseEditMode")]
    enum TimeFieldAttribute_UseEditMode: i32 {
        ApplyEditMode = 1i32,
        None = 0i32,
    }
}
