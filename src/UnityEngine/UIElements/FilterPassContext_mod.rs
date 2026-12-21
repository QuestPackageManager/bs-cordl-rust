use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FilterPassContext")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FilterPassContext", feature = "UnityEngine+UIElements+FilterPassContext")]
    struct FilterPassContext {
        fields {
            pub _filterFunction_k__BackingField: crate::UnityEngine::UIElements::FilterFunction,
            pub _filterPassIndex_k__BackingField: i32,
            pub _readsGamma_k__BackingField: bool,
            pub _writesGamma_k__BackingField: bool,
            pub _scaledPixelsPerPoint_k__BackingField: f32,
        }
        methods {
            inst fn get_filterFunction() -> crate::UnityEngine::UIElements::FilterFunction;
            inst fn get_readsGamma() -> bool;
            inst fn get_scaledPixelsPerPoint() -> f32;
            inst fn set_filterFunction(value: crate::UnityEngine::UIElements::FilterFunction);
            inst fn set_filterPassIndex(value: i32);
            inst fn set_readsGamma(value: bool);
            inst fn set_scaledPixelsPerPoint(value: f32);
            inst fn set_writesGamma(value: bool);
        }
    }
}
