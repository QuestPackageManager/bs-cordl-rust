use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionLevelModifiersViewController")]
cordl_type! {
    #[il2cpp("", "MissionLevelModifiersViewController", feature = "MissionLevelModifiersViewController")]
    class MissionLevelModifiersViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _gameplayModifiersModel: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>,
            pub _gameplayModifierInfoListItemsList: __il::Gc<crate::GlobalNamespace::GameplayModifierInfoListItemsList>,
            pub _modifiersPanel: __il::Gc<crate::UnityEngine::GameObject>,
            pub _titleText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn RefreshContent();
            inst fn Setup(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn _ctor() = ".ctor";
        }
    }
}
