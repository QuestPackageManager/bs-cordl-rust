use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayModifiersDropdown")]
cordl_type! {
    #[il2cpp("", "GameplayModifiersDropdown", feature = "GameplayModifiersDropdown")]
    class GameplayModifiersDropdown: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _simpleTextDropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub _gameplayModifiersModel: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>,
            pub didSelectCellWithIdxEvent: __il::Gc<crate::System::Action_1<i32>>,
            pub _gameplayModifiersData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::GameplayModifierMask, __il::Gc<__il::Il2CppString>>>>>,
        }
        consts {
            kModifierAllLocalizationKey: &'static str = "MODIFIER_ALL";
            kModifierNoneLocalizationKey: &'static str = "MODIFIER_NONE";
        }
        methods {
            inst fn GetIdxForGameplayModifierMask(gameplayModifierMask: crate::GlobalNamespace::GameplayModifierMask) -> i32;
            inst fn GetSelectedGameplayModifierMask() -> crate::GlobalNamespace::GameplayModifierMask;
            inst fn HandleSimpleTextDropdownDidSelectCellWithIdx(dropdownWithTableView: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SelectCellWithGameplayModifierMask(gameplayModifierMask: crate::GlobalNamespace::GameplayModifierMask);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn _get_gameplayModifiersData_b__9_0(value: crate::GlobalNamespace::GameplayModifierMask) -> __il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::GameplayModifierMask, __il::Gc<__il::Il2CppString>>> = "<get_gameplayModifiersData>b__9_0";
            inst fn add_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn get_gameplayModifiersData() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::GameplayModifierMask, __il::Gc<__il::Il2CppString>>>>>;
            inst fn remove_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
