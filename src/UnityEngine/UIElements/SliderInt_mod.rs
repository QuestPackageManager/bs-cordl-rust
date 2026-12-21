use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SliderInt")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SliderInt", feature = "UnityEngine+UIElements+SliderInt")]
    class SliderInt: crate::UnityEngine::UIElements::BaseSlider_1<i32> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+SliderInt+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::SliderInt_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+SliderInt+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::SliderInt_UxmlTraits;
        }
        methods {
            virtual(169) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: i32);
            virtual(175) fn ComputeValueAndDirectionFromClick(sliderLength: f32, dragElementLength: f32, dragElementPos: f32, dragElementLastPos: f32);
            virtual(174) fn ComputeValueFromKey(sliderKey: crate::UnityEngine::UIElements::BaseSlider_1_SliderKey<i32>, isShift: bool);
            ctor fn New_0();
            ctor fn New_Il2CppString_i32_i32_SliderDirection_f32_1(label: __il::Gc<__il::Il2CppString>, start: i32, end: i32, direction: crate::UnityEngine::UIElements::SliderDirection, pageSize: f32);
            virtual(173) fn ParseStringToValue(previousValue: __il::Gc<__il::Il2CppString>, newValue: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(170) fn SliderLerpUnclamped(a: i32, b: i32, interpolant: f32) -> i32;
            virtual(171) fn SliderNormalizeValue(currentValue: i32, lowerValue: i32, higherValue: i32) -> f32;
            virtual(172) fn SliderRange() -> i32;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_i32_i32_SliderDirection_f32_1(label: __il::Gc<__il::Il2CppString>, start: i32, end: i32, direction: crate::UnityEngine::UIElements::SliderDirection, pageSize: f32) = ".ctor";
            virtual(165) fn get_pageSize() -> f32;
            virtual(166) fn set_pageSize(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SliderInt+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SliderInt/UxmlFactory", feature = "UnityEngine+UIElements+SliderInt+UxmlFactory")]
    class SliderInt_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::SliderInt>, __il::Gc<crate::UnityEngine::UIElements::SliderInt_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SliderInt+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SliderInt/UxmlTraits", feature = "UnityEngine+UIElements+SliderInt+UxmlTraits")]
    class SliderInt_UxmlTraits: crate::UnityEngine::UIElements::BaseSlider_1_UxmlTraits_1<i32, __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>> {
        fields {
            pub m_LowValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_HighValue: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_PageSize: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_ShowInputField: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_Direction: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::SliderDirection>>,
            pub m_Inverted: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
