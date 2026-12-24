use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DropdownSettingsController")]
cordl_type! {
    #[il2cpp("", "DropdownSettingsController", feature = "DropdownSettingsController")]
    class DropdownSettingsController: crate::UnityEngine::MonoBehaviour, contract = DropdownSettingsController_Methods, marker = UnityObject {
        fields {
            pub _dropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub dropDownValueDidChangeEvent: __il::Gc<crate::System::Action>,
            pub _idx: i32,
            pub _numberOfElements: i32,
        }
        methods {
            abstract(5) fn ApplyValue(idx: i32);
            abstract(4) fn GetInitValues(idx: __il::ByRefMut<i32>, numberOfElements: __il::ByRefMut<i32>) -> bool;
            inst fn HandleDropdownValueDidChange(dropdownWithTableView: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Refresh(applyValue: bool);
            inst fn RefreshUI();
            abstract(6) fn TextForValue(idx: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn add_dropDownValueDidChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_dropDownValueDidChangeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
