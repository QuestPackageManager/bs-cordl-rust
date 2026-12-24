use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_QuestGraphicSettingsViewController")]
cordl_type! {
    #[il2cpp("", "QuestGraphicSettingsViewController", feature = "QuestGraphicSettingsViewController")]
    class QuestGraphicSettingsViewController: crate::GlobalNamespace::GraphicSettingsViewController, marker = UnityObject {
        fields {
            pub _mirror: __il::Gc<crate::GlobalNamespace::PresetsSettingsController>,
            pub _120HzMode: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _stinsonOnlyEntries: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn Handle120HzToggleValueChanged(newState: bool);
            inst fn HandleMirrorChanged(newValue: i32);
            ctor fn New();
            static fn ShouldShowStinsonEntries() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
