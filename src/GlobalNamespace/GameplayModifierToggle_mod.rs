use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayModifierToggle")]
cordl_type! {
    #[il2cpp("", "GameplayModifierToggle", feature = "GameplayModifierToggle")]
    class GameplayModifierToggle: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _gameplayModifier: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>,
            pub _nameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _multiplierText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _hoverTextSetter: __il::Gc<crate::HMUI::HoverTextSetter>,
            pub _icon: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _toggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _positiveColor: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_gameplayModifier() -> __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>;
            inst fn get_toggle() -> __il::Gc<crate::UnityEngine::UI::Toggle>;
        }
    }
}
