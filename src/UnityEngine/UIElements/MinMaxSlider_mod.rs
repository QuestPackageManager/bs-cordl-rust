use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MinMaxSlider")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MinMaxSlider", feature = "UnityEngine+UIElements+MinMaxSlider")]
    class MinMaxSlider: crate::UnityEngine::UIElements::BaseField_1<crate::UnityEngine::Vector2> {
        fields {
            pub _dragElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _dragMinThumb_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _dragMaxThumb_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _clampedDragger_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::ClampedDragger_1<f32>>,
            pub m_DragElementStartPos: crate::UnityEngine::Vector2,
            pub m_ValueStartPos: crate::UnityEngine::Vector2,
            pub m_DragState: crate::UnityEngine::UIElements::MinMaxSlider_DragState,
            pub m_MinLimit: f32,
            pub m_MaxLimit: f32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+MinMaxSlider+DragState")]
            pub DragState = crate::UnityEngine::UIElements::MinMaxSlider_DragState;
            #[cfg(feature = "UnityEngine+UIElements+MinMaxSlider+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::MinMaxSlider_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+MinMaxSlider+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::MinMaxSlider_UxmlTraits;
        }
        methods {
            inst fn ClampValues(valueToClamp: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            inst fn ComputeValueFromDraggingThumb(dragElementStartPos: f32, dragElementEndPos: f32);
            inst fn ComputeValueFromKey(leftDirection: bool, isShift: bool, moveState: crate::UnityEngine::UIElements::MinMaxSlider_DragState);
            inst fn ComputeValueFromPosition(positionToConvert: f32) -> f32;
            inst fn GetNavigationState() -> crate::UnityEngine::UIElements::MinMaxSlider_DragState;
            virtual(8) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New_0();
            ctor fn New_Il2CppString_f32_f32_f32_f32_1(label: __il::Gc<__il::Il2CppString>, minValue: f32, maxValue: f32, minLimit: f32, maxLimit: f32);
            inst fn OnBlur(evt: __il::Gc<crate::UnityEngine::UIElements::BlurEvent>);
            inst fn OnFocusIn(evt: __il::Gc<crate::UnityEngine::UIElements::FocusInEvent>);
            inst fn OnNavigationMove(evt: __il::Gc<crate::UnityEngine::UIElements::NavigationMoveEvent>);
            inst fn OnNavigationSubmit(evt: __il::Gc<crate::UnityEngine::UIElements::NavigationSubmitEvent>);
            virtual(150) fn RegisterEditingCallbacks();
            inst fn SetNavigationState(newState: crate::UnityEngine::UIElements::MinMaxSlider_DragState);
            inst fn SetSliderValueFromClick();
            inst fn SetSliderValueFromDrag();
            virtual(153) fn SetValueWithoutNotify(newValue: crate::UnityEngine::Vector2);
            inst fn SliderLerpUnclamped(a: f32, b: f32, interpolant: f32) -> f32;
            inst fn SliderNormalizeValue(currentValue: f32, lowerValue: f32, higherValue: f32) -> f32;
            virtual(151) fn UnregisterEditingCallbacks();
            inst fn UpdateDragElementPosition_1() = "UpdateDragElementPosition";
            inst fn UpdateDragElementPosition_GeometryChangedEvent0(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>) = "UpdateDragElementPosition";
            virtual(152) fn UpdateMixedValueContent();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_f32_f32_f32_f32_1(label: __il::Gc<__il::Il2CppString>, minValue: f32, maxValue: f32, minLimit: f32, maxLimit: f32) = ".ctor";
            inst fn get_clampedDragger() -> __il::Gc<crate::UnityEngine::UIElements::ClampedDragger_1<f32>>;
            inst fn get_dragElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_dragMaxThumb() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_dragMinThumb() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_highLimit() -> f32;
            inst fn get_lowLimit() -> f32;
            inst fn get_maxValue() -> f32;
            inst fn get_minValue() -> f32;
            inst fn get_range() -> f32;
            virtual(143) fn get_value() -> crate::UnityEngine::Vector2;
            inst fn set_clampedDragger(value: __il::Gc<crate::UnityEngine::UIElements::ClampedDragger_1<f32>>);
            inst fn set_dragElement(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_dragMaxThumb(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_dragMinThumb(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_highLimit(value: f32);
            inst fn set_lowLimit(value: f32);
            inst fn set_maxValue(value: f32);
            inst fn set_minValue(value: f32);
            virtual(144) fn set_value(value: crate::UnityEngine::Vector2);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MinMaxSlider+DragState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MinMaxSlider/DragState")]
    enum MinMaxSlider_DragState: i32 {
        MaxThumb = 1i32,
        MiddleThumb = 2i32,
        MinThumb = 0i32,
        NoThumb = 3i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MinMaxSlider+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MinMaxSlider/UxmlFactory", feature = "UnityEngine+UIElements+MinMaxSlider+UxmlFactory")]
    class MinMaxSlider_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::MinMaxSlider>, __il::Gc<crate::UnityEngine::UIElements::MinMaxSlider_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MinMaxSlider+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MinMaxSlider/UxmlTraits", feature = "UnityEngine+UIElements+MinMaxSlider+UxmlTraits")]
    class MinMaxSlider_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<crate::UnityEngine::Vector2> {
        fields {
            pub m_MinValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_MaxValue: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_LowLimit: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_HighLimit: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
