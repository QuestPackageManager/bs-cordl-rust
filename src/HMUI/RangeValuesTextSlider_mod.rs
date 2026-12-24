use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+RangeValuesTextSlider")]
cordl_type! {
    #[il2cpp("HMUI", "RangeValuesTextSlider", feature = "HMUI+RangeValuesTextSlider")]
    class RangeValuesTextSlider: crate::HMUI::TextSlider, fields_at = 0x144, marker = UnityObject {
        fields {
            pub _minValue: f32,
            pub _maxValue: f32,
            pub _decButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _incButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub valueDidChangeEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::RangeValuesTextSlider>, f32>>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
        }
        methods {
            virtual(4) fn Awake();
            inst fn ConvertFromNormalizedValue(normalizedValue: f32) -> f32;
            inst fn HandleNormalizedValueDidChange(slider: __il::Gc<crate::HMUI::TextSlider>, normalizedValue: f32);
            ctor fn New();
            inst fn NormalizeValue(rangeValue: f32) -> f32;
            virtual(8) fn OnDestroy();
            virtual(54) fn TextForNormalizedValue(normalizedValue: f32) -> __il::Gc<__il::Il2CppString>;
            virtual(55) fn TextForValue(value: f32) -> __il::Gc<__il::Il2CppString>;
            inst fn _Awake_b__19_0() = "<Awake>b__19_0";
            inst fn _Awake_b__19_1() = "<Awake>b__19_1";
            inst fn _ctor() = ".ctor";
            inst fn add_valueDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::RangeValuesTextSlider>, f32>>);
            inst fn get_maxValue() -> f32;
            inst fn get_minValue() -> f32;
            inst fn get_value() -> f32;
            inst fn remove_valueDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::RangeValuesTextSlider>, f32>>);
            inst fn set_interactable(value: bool);
            inst fn set_maxValue(value: f32);
            inst fn set_minValue(value: f32);
            inst fn set_value(value: f32);
        }
    }
}
