use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PresetsSettingsController")]
cordl_type! {
    #[il2cpp("", "PresetsSettingsController", feature = "PresetsSettingsController")]
    class PresetsSettingsController: crate::GlobalNamespace::ListSettingsController, marker = UnityObject {
        fields {
            pub _presets: __il::Gc<crate::GlobalNamespace::NamedPresetsSO>,
            pub _limitNumberOfElements: bool,
            pub _numberOfElementsLimit: i32,
            pub _customIndex: i32,
            pub valueDidChangeEvent: __il::Gc<crate::System::Action_1<i32>>,
        }
        methods {
            virtual(8) fn ApplyValue(idx: i32);
            virtual(7) fn GetInitValues(idx: __il::ByRefMut<i32>, numberOfElements: __il::ByRefMut<i32>) -> bool;
            inst fn GetValue() -> i32;
            ctor fn New();
            inst fn SetInteractable(interactable: bool);
            inst fn SetNumberOfElementsLimit(numberOfElementsLimit: i32);
            inst fn SetValue(index: i32);
            virtual(9) fn TextForValue(idx: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn add_valueDidChangeEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn remove_valueDidChangeEvent(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
