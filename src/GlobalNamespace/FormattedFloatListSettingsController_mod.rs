use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FormattedFloatListSettingsController")]
cordl_type! {
    #[il2cpp("", "FormattedFloatListSettingsController", feature = "FormattedFloatListSettingsController")]
    class FormattedFloatListSettingsController: crate::GlobalNamespace::ListSettingsController, marker = UnityObject {
        fields {
            pub _values: __il::Gc<__il::Il2CppArray<f32>>,
            pub _formattingString: __il::Gc<__il::Il2CppString>,
            pub valueType: crate::GlobalNamespace::FormattedFloatListSettingsController_ValueType,
            pub valueDidChangeEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, f32>>,
            pub _value: f32,
            pub _min: f32,
            pub _max: f32,
            pub _hasValue: bool,
        }
        types {
            #[cfg(feature = "FormattedFloatListSettingsController+ValueType")]
            pub ValueType = crate::GlobalNamespace::FormattedFloatListSettingsController_ValueType;
        }
        methods {
            virtual(8) fn ApplyValue(idx: i32);
            virtual(7) fn GetInitValues(idx: __il::ByRefMut<i32>, numberOfElements: __il::ByRefMut<i32>) -> bool;
            ctor fn New();
            inst fn SetValue(value: f32, callCallback: bool);
            virtual(9) fn TextForValue(idx: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn add_valueDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, f32>>);
            inst fn get_value() -> f32;
            inst fn get_values() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn remove_valueDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, f32>>);
            inst fn set_values(value: __il::Gc<__il::Il2CppArray<f32>>);
        }
    }
}
#[cfg(feature = "cordl_class_FormattedFloatListSettingsController+ValueType")]
cordl_type! {
    #[il2cpp("", "FormattedFloatListSettingsController/ValueType")]
    enum FormattedFloatListSettingsController_ValueType: i32 {
        InvertedNormalized = 2i32,
        Normal = 0i32,
        Normalized = 1i32,
    }
}
