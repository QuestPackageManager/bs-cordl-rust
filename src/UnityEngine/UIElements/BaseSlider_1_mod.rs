use crate::__cordl::prelude::*;
// The parent, `crate::UnityEngine::UIElements::BaseField_1<TValueType>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseSlider_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseSlider`1", feature = "UnityEngine+UIElements+BaseSlider_1")]
    class BaseSlider_1<TValueType>: crate::UnityEngine::UIElements::BaseField_1<TValueType>, parent_fields = 0x2d8 {
        __cordl_parent_m_LabelWidthRatio: f32,
        __cordl_parent_m_LabelExtraPadding: f32,
        __cordl_parent_m_LabelBaseMinWidth: f32,
        __cordl_parent_m_VisualInput: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent_expressionEvaluated: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ExpressionEvaluator_Expression>>>,
        __cordl_parent_viewDataRestored: __il::Gc<crate::System::Action>,
        __cordl_parent_m_Value: TValueType,
        __cordl_parent_onValidateValue: __il::Gc<crate::System::Func_2<TValueType, TValueType>>,
        __cordl_parent__dispatchMode_k__BackingField: crate::UnityEngine::UIElements::DispatchMode,
        __cordl_parent__labelElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Label>,
        __cordl_parent_m_ShowMixedValue: bool,
        __cordl_parent_m_MixedValueLabel: __il::Gc<crate::UnityEngine::UIElements::Label>,
        __cordl_parent_m_SkipValidation: bool,
        __cordl_parent_m_CachedContextWidthElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent_m_CachedInspectorElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent__UnityEngine_UIElements_IEditableElement_editingStarted_k__BackingField: __il::Gc<crate::System::Action>,
        __cordl_parent__UnityEngine_UIElements_IEditableElement_editingEnded_k__BackingField: __il::Gc<crate::System::Action>,
    }, contract = BaseSlider_1_Methods {
        implements {
            crate::UnityEngine::UIElements::IValueField_1<TValueType>,
        }
        fields {
            pub _dragContainer_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _dragElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _trackElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _dragBorderElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _inputTextField_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::TextField>,
            pub _fillElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_AdjustedPageSizeFromClick: f32,
            pub m_IsEditingTextField: bool,
            pub m_Fill: bool,
            pub m_LowValue: TValueType,
            pub m_HighValue: TValueType,
            pub m_PageSize: f32,
            pub m_ShowInputField: bool,
            pub _clamped_k__BackingField: bool,
            pub _clampedDragger_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::ClampedDragger_1<TValueType>>,
            pub m_DragElementStartPos: crate::UnityEngine::Rect,
            pub onSetValueWithoutNotify: __il::Gc<crate::System::Action_1<TValueType>>,
            pub m_Direction: crate::UnityEngine::UIElements::SliderDirection,
            pub m_Inverted: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BaseSlider_1+SliderKey")]
            pub SliderKey = crate::UnityEngine::UIElements::BaseSlider_1_SliderKey<TValueType>;
            #[cfg(feature = "UnityEngine+UIElements+BaseSlider_1+UxmlTraits_1")]
            pub UxmlTraits_1<TValueUxmlAttributeType> = crate::UnityEngine::UIElements::BaseSlider_1_UxmlTraits_1<TValueType, TValueUxmlAttributeType>;
        }
        methods {
            inst fn AdjustDragElement(factor: f32);
            virtual(169) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: TValueType);
            inst fn Clamp(value: TValueType, lowBound: TValueType, highBound: TValueType) -> TValueType;
            inst fn ClampValue();
            virtual(175) fn ComputeValueAndDirectionFromClick(sliderLength: f32, dragElementLength: f32, dragElementPos: f32, dragElementLastPos: f32);
            inst fn ComputeValueAndDirectionFromDrag(sliderLength: f32, dragElementLength: f32, dragElementPos: f32);
            abstract(174) fn ComputeValueFromKey(sliderKey: crate::UnityEngine::UIElements::BaseSlider_1_SliderKey<TValueType>, isShift: bool);
            virtual(12) fn ExecuteDefaultAction(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn GetClampedValue(newValue: TValueType) -> TValueType;
            static fn GetClosestPowerOfTen(positiveNumber: f32) -> f32;
            virtual(8) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New(label: __il::Gc<__il::Il2CppString>, start: TValueType, end: TValueType, direction: crate::UnityEngine::UIElements::SliderDirection, pageSize: f32);
            inst fn OnFocusIn(evt: __il::Gc<crate::UnityEngine::UIElements::FocusInEvent>);
            inst fn OnFocusOut(evt: __il::Gc<crate::UnityEngine::UIElements::FocusOutEvent>);
            inst fn OnKeyDown(evt: __il::Gc<crate::UnityEngine::UIElements::KeyDownEvent>);
            inst fn OnNavigationMove(evt: __il::Gc<crate::UnityEngine::UIElements::NavigationMoveEvent>);
            inst fn OnNavigationSubmit(evt: __il::Gc<crate::UnityEngine::UIElements::NavigationSubmitEvent>);
            inst fn OnTextFieldFocusIn(evt: __il::Gc<crate::UnityEngine::UIElements::FocusInEvent>);
            inst fn OnTextFieldFocusOut(evt: __il::Gc<crate::UnityEngine::UIElements::FocusOutEvent>);
            inst fn OnTextFieldValueChange(evt: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<__il::Gc<__il::Il2CppString>>>);
            virtual(135) fn OnViewDataReady();
            abstract(173) fn ParseStringToValue(previousValue: __il::Gc<__il::Il2CppString>, newValue: __il::Gc<__il::Il2CppString>) -> TValueType;
            virtual(156) fn RegisterEditingCallbacks();
            static fn RoundToMultipleOf(value: f32, roundingValue: f32) -> f32;
            inst fn SameValues(a: f32, b: f32, epsilon: f32) -> bool;
            inst fn SetHighValueWithoutNotify(newHighValue: TValueType);
            inst fn SetSliderValueFromClick();
            inst fn SetSliderValueFromDrag();
            virtual(159) fn SetValueWithoutNotify(newValue: TValueType);
            inst fn SliderLerpDirectionalUnclamped(a: TValueType, b: TValueType, positionInterpolant: f32) -> TValueType;
            abstract(170) fn SliderLerpUnclamped(a: TValueType, b: TValueType, interpolant: f32) -> TValueType;
            abstract(171) fn SliderNormalizeValue(currentValue: TValueType, lowerValue: TValueType, higherValue: TValueType) -> f32;
            abstract(172) fn SliderRange() -> TValueType;
            inst fn UnityEngine_UIElements_IValueField_TValueType__StartDragging() = "UnityEngine.UIElements.IValueField<TValueType>.StartDragging";
            inst fn UnityEngine_UIElements_IValueField_TValueType__StopDragging() = "UnityEngine.UIElements.IValueField<TValueType>.StopDragging";
            virtual(157) fn UnregisterEditingCallbacks();
            inst fn UpdateDragElementPosition_1() = "UpdateDragElementPosition";
            inst fn UpdateDragElementPosition_GeometryChangedEvent0(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>) = "UpdateDragElementPosition";
            inst fn UpdateFill(normalizedValue: f32);
            virtual(158) fn UpdateMixedValueContent();
            inst fn UpdateTextFieldValue();
            inst fn UpdateTextFieldVisibility();
            inst fn _ctor(label: __il::Gc<__il::Il2CppString>, start: TValueType, end: TValueType, direction: crate::UnityEngine::UIElements::SliderDirection, pageSize: f32) = ".ctor";
            inst fn add_onSetValueWithoutNotify(value: __il::Gc<crate::System::Action_1<TValueType>>);
            virtual(154) fn get_canSwitchToMixedValue() -> bool;
            inst fn get_clamped() -> bool;
            inst fn get_clampedDragger() -> __il::Gc<crate::UnityEngine::UIElements::ClampedDragger_1<TValueType>>;
            inst fn get_direction() -> crate::UnityEngine::UIElements::SliderDirection;
            inst fn get_dragBorderElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_dragContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_dragElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_fill() -> bool;
            inst fn get_fillElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_highValue() -> TValueType;
            inst fn get_inputTextField() -> __il::Gc<crate::UnityEngine::UIElements::TextField>;
            inst fn get_inverted() -> bool;
            inst fn get_lowValue() -> TValueType;
            virtual(165) fn get_pageSize() -> f32;
            inst fn get_range() -> TValueType;
            virtual(167) fn get_showInputField() -> bool;
            inst fn get_trackElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            virtual(148) fn get_value() -> TValueType;
            inst fn remove_onSetValueWithoutNotify(value: __il::Gc<crate::System::Action_1<TValueType>>);
            inst fn set_clamped(value: bool);
            inst fn set_clampedDragger(value: __il::Gc<crate::UnityEngine::UIElements::ClampedDragger_1<TValueType>>);
            inst fn set_direction(value: crate::UnityEngine::UIElements::SliderDirection);
            inst fn set_dragBorderElement(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_dragContainer(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_dragElement(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_fill(value: bool);
            inst fn set_fillElement(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_highValue(value: TValueType);
            inst fn set_inputTextField(value: __il::Gc<crate::UnityEngine::UIElements::TextField>);
            inst fn set_inverted(value: bool);
            inst fn set_lowValue(value: TValueType);
            virtual(166) fn set_pageSize(value: f32);
            virtual(168) fn set_showInputField(value: bool);
            inst fn set_trackElement(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(149) fn set_value(value: TValueType);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseSlider_1+SliderKey")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseSlider`1/SliderKey")]
    enum BaseSlider_1_SliderKey<TValueType>: i32 {
        Higher = 4i32,
        HigherPage = 5i32,
        Highest = 6i32,
        Lower = 3i32,
        LowerPage = 2i32,
        Lowest = 1i32,
        None = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseSlider_1+UxmlTraits_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseSlider`1/UxmlTraits`1", feature = "UnityEngine+UIElements+BaseSlider_1+UxmlTraits_1")]
    class BaseSlider_1_UxmlTraits_1<TValueType, TValueUxmlAttributeType>: crate::UnityEngine::UIElements::BaseFieldTraits_2<TValueType, TValueUxmlAttributeType> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
