use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FormattedIntListSettingsController")]
cordl_type! {
    #[il2cpp("", "FormattedIntListSettingsController", feature = "FormattedIntListSettingsController")]
    class FormattedIntListSettingsController: crate::GlobalNamespace::ListSettingsController, marker = UnityObject {
        fields {
            pub _minValue: i32,
            pub _maxValue: i32,
            pub _formattingString: __il::Gc<__il::Il2CppString>,
            pub valueDidChangeEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::FormattedIntListSettingsController>, i32>>,
            pub _value: i32,
        }
        methods {
            virtual(8) fn ApplyValue(idx: i32);
            virtual(7) fn GetInitValues(idx: __il::ByRefMut<i32>, numberOfElements: __il::ByRefMut<i32>) -> bool;
            ctor fn New();
            inst fn SetValue(value: i32, callCallback: bool);
            virtual(9) fn TextForValue(idx: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn add_valueDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::FormattedIntListSettingsController>, i32>>);
            inst fn get_value() -> i32;
            inst fn remove_valueDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::FormattedIntListSettingsController>, i32>>);
        }
    }
}
