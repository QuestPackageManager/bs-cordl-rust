use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+VerticalScrollIndicator")]
cordl_type! {
    #[il2cpp("HMUI", "VerticalScrollIndicator", feature = "HMUI+VerticalScrollIndicator")]
    class VerticalScrollIndicator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _handle: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _padding: f32,
            pub _minHandleHeight: f32,
            pub _progress: f32,
            pub _normalizedPageHeight: f32,
        }
        methods {
            ctor fn New();
            inst fn OnEnable();
            inst fn RefreshHandle();
            inst fn _ctor() = ".ctor";
            inst fn get_handle() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_normalizedPageHeight() -> f32;
            inst fn get_progress() -> f32;
            inst fn set_normalizedPageHeight(value: f32);
            inst fn set_progress(value: f32);
        }
    }
}
