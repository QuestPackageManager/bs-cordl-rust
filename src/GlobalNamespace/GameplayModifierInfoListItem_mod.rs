use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayModifierInfoListItem")]
cordl_type! {
    #[il2cpp("", "GameplayModifierInfoListItem", feature = "GameplayModifierInfoListItem")]
    class GameplayModifierInfoListItem: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _hoverHint: __il::Gc<crate::HMUI::HoverHint>,
            pub _iconImage: __il::Gc<crate::UnityEngine::UI::Image>,
        }
        methods {
            ctor fn New();
            inst fn SetModifier(modifierParam: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>, showName: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
