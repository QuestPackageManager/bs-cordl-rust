use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectModifiersViewController")]
cordl_type! {
    #[il2cpp("", "SelectModifiersViewController", feature = "SelectModifiersViewController")]
    class SelectModifiersViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _gameplayModifiersPanelController: __il::Gc<crate::GlobalNamespace::GameplayModifiersPanelController>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn Setup(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn _ctor() = ".ctor";
            inst fn get_gameplayModifiers() -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
        }
    }
}
