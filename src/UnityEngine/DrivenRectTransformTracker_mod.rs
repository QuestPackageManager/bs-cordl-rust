use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+DrivenRectTransformTracker")]
cordl_type! {
    #[il2cpp("UnityEngine", "DrivenRectTransformTracker", feature = "UnityEngine+DrivenRectTransformTracker")]
    struct DrivenRectTransformTracker, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Add(driver: __il::Gc<crate::UnityEngine::Object>, rectTransform: __il::Gc<crate::UnityEngine::RectTransform>, drivenProperties: crate::UnityEngine::DrivenTransformProperties);
            inst fn Clear();
        }
    }
}
