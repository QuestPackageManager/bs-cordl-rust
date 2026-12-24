use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+TimeSlider")]
cordl_type! {
    #[il2cpp("HMUI", "TimeSlider", feature = "HMUI+TimeSlider")]
    class TimeSlider: crate::HMUI::RangeValuesTextSlider, marker = UnityObject {
        fields {
            pub _timeType: crate::HMUI::TimeSlider_TimeType,
            pub _valuesValid: bool,
            pub _lowerValue: f32,
            pub _upperValue: f32,
        }
        types {
            #[cfg(feature = "HMUI+TimeSlider+TimeType")]
            pub TimeType = crate::HMUI::TimeSlider_TimeType;
        }
        methods {
            static fn FormatTimeSpan(ts: crate::System::TimeSpan) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn SetBounds(valuesValid: bool, lowerValue: f32, upperValue: f32);
            virtual(55) fn TextForValue(value: f32) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+TimeSlider+TimeType")]
cordl_type! {
    #[il2cpp("HMUI", "TimeSlider/TimeType")]
    enum TimeSlider_TimeType: i32 {
        Default = 0i32,
        Milliseconds = 1i32,
        Normalized = 2i32,
    }
}
