use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+HoverHintPanel")]
cordl_type! {
    #[il2cpp("HMUI", "HoverHintPanel", feature = "HMUI+HoverHintPanel")]
    class HoverHintPanel: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _padding: crate::UnityEngine::Vector2,
            pub _containerPadding: crate::UnityEngine::Vector2,
            pub _separator: f32,
            pub _zOffset: f32,
            pub _isShown_k__BackingField: bool,
        }
        methods {
            inst fn Awake();
            inst fn CalculatePanelPosition(containerSize: crate::UnityEngine::Vector2, spawnRect: crate::UnityEngine::Rect, panelSize: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            inst fn Hide();
            ctor fn New();
            inst fn Show(text: __il::Gc<__il::Il2CppString>, parent: __il::Gc<crate::UnityEngine::Transform>, containerSize: crate::UnityEngine::Vector2, spawnRect: crate::UnityEngine::Rect);
            inst fn _ctor() = ".ctor";
            inst fn get_isShown() -> bool;
            inst fn set_isShown(value: bool);
        }
    }
}
