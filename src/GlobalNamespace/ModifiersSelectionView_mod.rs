use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModifiersSelectionView")]
cordl_type! {
    #[il2cpp("", "ModifiersSelectionView", feature = "ModifiersSelectionView")]
    class ModifiersSelectionView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _modifierInfoList: __il::Gc<crate::GlobalNamespace::GameplayModifierInfoListItemsList>,
            pub _noModifiersText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _gameplayModifiersModel: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>,
        }
        methods {
            ctor fn New();
            virtual(4) fn SetGameplayModifiers(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn _ctor() = ".ctor";
        }
    }
}
