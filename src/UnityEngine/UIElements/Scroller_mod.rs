use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Scroller")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Scroller", feature = "UnityEngine+UIElements+Scroller")]
    class Scroller: crate::UnityEngine::UIElements::VisualElement {
        fields {
            pub valueChanged: __il::Gc<crate::System::Action_1<f32>>,
            pub _slider_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Slider>,
            pub _lowButton_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::RepeatButton>,
            pub _highButton_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::RepeatButton>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Scroller+ScrollerSlider")]
            pub ScrollerSlider = crate::UnityEngine::UIElements::Scroller_ScrollerSlider;
            #[cfg(feature = "UnityEngine+UIElements+Scroller+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Scroller_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Scroller+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Scroller_UxmlTraits;
        }
        methods {
            inst fn Adjust(factor: f32);
            ctor fn New_0();
            ctor fn New_f32_f32_Action_1_SliderDirection1(lowValue: f32, highValue: f32, valueChanged: __il::Gc<crate::System::Action_1<f32>>, direction: crate::UnityEngine::UIElements::SliderDirection);
            inst fn OnSliderValueChange(evt: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<f32>>);
            inst fn ScrollPageDown_0() = "ScrollPageDown";
            inst fn ScrollPageDown_f32_1(factor: f32) = "ScrollPageDown";
            inst fn ScrollPageUp_0() = "ScrollPageUp";
            inst fn ScrollPageUp_f32_1(factor: f32) = "ScrollPageUp";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_f32_f32_Action_1_SliderDirection1(lowValue: f32, highValue: f32, valueChanged: __il::Gc<crate::System::Action_1<f32>>, direction: crate::UnityEngine::UIElements::SliderDirection) = ".ctor";
            inst fn add_valueChanged(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn get_direction() -> crate::UnityEngine::UIElements::SliderDirection;
            inst fn get_highButton() -> __il::Gc<crate::UnityEngine::UIElements::RepeatButton>;
            inst fn get_highValue() -> f32;
            inst fn get_lowButton() -> __il::Gc<crate::UnityEngine::UIElements::RepeatButton>;
            inst fn get_lowValue() -> f32;
            inst fn get_slider() -> __il::Gc<crate::UnityEngine::UIElements::Slider>;
            inst fn get_value() -> f32;
            inst fn remove_valueChanged(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn set_direction(value: crate::UnityEngine::UIElements::SliderDirection);
            inst fn set_highValue(value: f32);
            inst fn set_lowValue(value: f32);
            inst fn set_value(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Scroller+ScrollerSlider")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Scroller/ScrollerSlider", feature = "UnityEngine+UIElements+Scroller+ScrollerSlider")]
    class Scroller_ScrollerSlider: crate::UnityEngine::UIElements::Slider {
        methods {
            ctor fn New(start: f32, end: f32, direction: crate::UnityEngine::UIElements::SliderDirection, pageSize: f32);
            virtual(165) fn SliderNormalizeValue(currentValue: f32, lowerValue: f32, higherValue: f32) -> f32;
            inst fn _ctor(start: f32, end: f32, direction: crate::UnityEngine::UIElements::SliderDirection, pageSize: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Scroller+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Scroller/UxmlFactory", feature = "UnityEngine+UIElements+Scroller+UxmlFactory")]
    class Scroller_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Scroller>, __il::Gc<crate::UnityEngine::UIElements::Scroller_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Scroller+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Scroller/UxmlTraits", feature = "UnityEngine+UIElements+Scroller+UxmlTraits")]
    class Scroller_UxmlTraits: crate::UnityEngine::UIElements::VisualElement_UxmlTraits {
        fields {
            pub m_LowValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_HighValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_Direction: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::SliderDirection>>,
            pub m_Value: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
