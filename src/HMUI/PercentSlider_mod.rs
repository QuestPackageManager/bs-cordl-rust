use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+PercentSlider")]
cordl_type! {
    #[il2cpp("HMUI", "PercentSlider", feature = "HMUI+PercentSlider")]
    class PercentSlider: crate::HMUI::RangeValuesTextSlider, marker = UnityObject {
        methods {
            ctor fn New();
            virtual(55) fn TextForValue(value: f32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
