use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_DefaultControls")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_DefaultControls", feature = "TMPro+TMP_DefaultControls")]
    class TMP_DefaultControls: __il::Il2CppObject {
        consts {
            kThickHeight: f32 = 30f32;
            kThinHeight: f32 = 20f32;
            kWidth: f32 = 160f32;
        }
        types {
            #[cfg(feature = "TMPro+TMP_DefaultControls+Resources")]
            pub Resources = crate::TMPro::TMP_DefaultControls_Resources;
        }
        methods {
            static fn AddComponent<T>(go: __il::Gc<crate::UnityEngine::GameObject>) -> T;
            static fn CreateButton(resources: crate::TMPro::TMP_DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateDropdown(resources: crate::TMPro::TMP_DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateInputField(resources: crate::TMPro::TMP_DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateScrollbar(resources: crate::TMPro::TMP_DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateText(resources: crate::TMPro::TMP_DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateUIElementRoot(name: __il::Gc<__il::Il2CppString>, _cordl_size: crate::UnityEngine::Vector2) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateUIObject(name: __il::Gc<__il::Il2CppString>, parent: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn SetDefaultColorTransitionValues(slider: __il::Gc<crate::UnityEngine::UI::Selectable>);
            static fn SetDefaultTextValues(lbl: __il::Gc<crate::TMPro::TMP_Text>);
            static fn SetLayerRecursively(go: __il::Gc<crate::UnityEngine::GameObject>, layer: i32);
            static fn SetParentAndAlign(child: __il::Gc<crate::UnityEngine::GameObject>, parent: __il::Gc<crate::UnityEngine::GameObject>);
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_DefaultControls+Resources")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_DefaultControls/Resources", feature = "TMPro+TMP_DefaultControls+Resources")]
    struct TMP_DefaultControls_Resources {
        fields {
            pub standard: __il::Gc<crate::UnityEngine::Sprite>,
            pub background: __il::Gc<crate::UnityEngine::Sprite>,
            pub inputField: __il::Gc<crate::UnityEngine::Sprite>,
            pub knob: __il::Gc<crate::UnityEngine::Sprite>,
            pub checkmark: __il::Gc<crate::UnityEngine::Sprite>,
            pub dropdown: __il::Gc<crate::UnityEngine::Sprite>,
            pub mask: __il::Gc<crate::UnityEngine::Sprite>,
        }
    }
}
