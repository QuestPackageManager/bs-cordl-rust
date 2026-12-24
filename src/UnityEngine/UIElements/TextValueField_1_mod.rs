use crate::__cordl::prelude::*;
// The parent, `crate::UnityEngine::UIElements::TextInputBaseField_1<TValueType>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextValueField_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextValueField`1", feature = "UnityEngine+UIElements+TextValueField_1")]
    class TextValueField_1<TValueType>: crate::UnityEngine::UIElements::TextInputBaseField_1<TValueType>, parent_fields = 0x2d8 {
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
        __cordl_parent_m_TextInputBase: __il::Gc<crate::UnityEngine::UIElements::TextInputBaseField_1_TextInputBase<TValueType>>,
        __cordl_parent_m_UpdateTextFromValue: bool,
    }, contract = TextValueField_1_Methods {
        implements {
            crate::UnityEngine::UIElements::IValueField_1<TValueType>,
        }
        fields {
            pub m_Dragger: __il::Gc<crate::UnityEngine::UIElements::BaseFieldMouseDragger>,
            pub m_ForceUpdateDisplay: bool,
            pub m_SupportExpressions: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TextValueField_1+TextValueInput")]
            pub TextValueInput = crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<TValueType>;
        }
        methods {
            inst fn AddLabelDragger<TDraggerType>();
            abstract(170) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: TValueType);
            virtual(171) fn CanTryParse(textString: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn EnableLabelDragger(enable: bool);
            virtual(8) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New(label: __il::Gc<__il::Il2CppString>, maxLength: i32, textValueInput: __il::Gc<crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<TValueType>>);
            inst fn OnIsReadOnlyChanged(newValue: bool);
            virtual(135) fn OnViewDataReady();
            virtual(156) fn RegisterEditingCallbacks();
            virtual(159) fn SetValueWithoutNotify(newValue: TValueType);
            inst fn StartDragging();
            inst fn StopDragging();
            virtual(157) fn UnregisterEditingCallbacks();
            virtual(164) fn UpdateTextFromValue();
            virtual(163) fn UpdateValueFromText();
            inst fn _ctor(label: __il::Gc<__il::Il2CppString>, maxLength: i32, textValueInput: __il::Gc<crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<TValueType>>) = ".ctor";
            inst fn get_formatString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_supportExpressions() -> bool;
            inst fn get_textValueInput() -> __il::Gc<crate::UnityEngine::UIElements::TextValueField_1_TextValueInput<TValueType>>;
            inst fn set_formatString(value: __il::Gc<__il::Il2CppString>);
            inst fn set_supportExpressions(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextValueField_1+TextValueInput")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextValueField`1/TextValueInput", feature = "UnityEngine+UIElements+TextValueField_1+TextValueInput")]
    class TextValueField_1_TextValueInput<TValueType>: crate::UnityEngine::UIElements::TextInputBaseField_1_TextInputBase<TValueType>, contract = TextValueField_1_TextValueInput_Methods {
        fields {
            pub _formatString_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(142) fn AcceptCharacter(c: __il::Il2CppChar) -> bool;
            abstract(144) fn ApplyInputDeviceDelta(delta: crate::UnityEngine::Vector3, speed: crate::UnityEngine::UIElements::DeltaSpeed, startValue: TValueType);
            ctor fn New();
            inst fn StartDragging();
            inst fn StopDragging();
            virtual(141) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> TValueType;
            abstract(145) fn ValueToString(value: TValueType) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            abstract(143) fn get_allowedCharacters() -> __il::Gc<__il::Il2CppString>;
            inst fn get_formatString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textValueFieldParent() -> __il::Gc<crate::UnityEngine::UIElements::TextValueField_1<TValueType>>;
            inst fn set_formatString(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
