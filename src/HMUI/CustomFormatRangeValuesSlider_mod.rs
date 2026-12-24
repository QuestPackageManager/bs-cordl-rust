use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+CustomFormatRangeValuesSlider")]
cordl_type! {
    #[il2cpp("HMUI", "CustomFormatRangeValuesSlider", feature = "HMUI+CustomFormatRangeValuesSlider")]
    class CustomFormatRangeValuesSlider: crate::HMUI::RangeValuesTextSlider, marker = UnityObject {
        fields {
            pub _formatString: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            virtual(55) fn TextForValue(value: f32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
