use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Slider")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Slider", feature = "UnityEngine+UIElements+Slider")]
    class Slider: crate::UnityEngine::UIElements::BaseSlider_1<f32> {
        types {
            #[cfg(feature = "UnityEngine+UIElements+Slider+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Slider_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Slider+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Slider_UxmlTraits;
        }
        methods {
            virtual(169) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: f32);
            virtual(174) fn ComputeValueFromKey(sliderKey: crate::UnityEngine::UIElements::BaseSlider_1_SliderKey<f32>, isShift: bool);
            ctor fn New_0();
            ctor fn New_Il2CppString_f32_f32_SliderDirection_f32_2(label: __il::Gc<__il::Il2CppString>, start: f32, end: f32, direction: crate::UnityEngine::UIElements::SliderDirection, pageSize: f32);
            ctor fn New_f32_f32_SliderDirection_f32_1(start: f32, end: f32, direction: crate::UnityEngine::UIElements::SliderDirection, pageSize: f32);
            virtual(173) fn ParseStringToValue(previousValue: __il::Gc<__il::Il2CppString>, newValue: __il::Gc<__il::Il2CppString>) -> f32;
            virtual(170) fn SliderLerpUnclamped(a: f32, b: f32, interpolant: f32) -> f32;
            virtual(171) fn SliderNormalizeValue(currentValue: f32, lowerValue: f32, higherValue: f32) -> f32;
            virtual(172) fn SliderRange() -> f32;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_f32_f32_SliderDirection_f32_2(label: __il::Gc<__il::Il2CppString>, start: f32, end: f32, direction: crate::UnityEngine::UIElements::SliderDirection, pageSize: f32) = ".ctor";
            inst fn _ctor_f32_f32_SliderDirection_f32_1(start: f32, end: f32, direction: crate::UnityEngine::UIElements::SliderDirection, pageSize: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Slider+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Slider/UxmlFactory", feature = "UnityEngine+UIElements+Slider+UxmlFactory")]
    class Slider_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Slider>, __il::Gc<crate::UnityEngine::UIElements::Slider_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Slider+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Slider/UxmlTraits", feature = "UnityEngine+UIElements+Slider+UxmlTraits")]
    class Slider_UxmlTraits: crate::UnityEngine::UIElements::BaseSlider_1_UxmlTraits_1<f32, __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>> {
        fields {
            pub m_LowValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_HighValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_PageSize: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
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
