use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseField_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseField`1", feature = "UnityEngine+UIElements+BaseField_1")]
    class BaseField_1<TValueType>: crate::UnityEngine::UIElements::BindableElement, contract = BaseField_1_Methods {
        implements {
            crate::UnityEngine::UIElements::IEditableElement,
            crate::UnityEngine::UIElements::INotifyValueChanged_1<TValueType>,
        }
        fields {
            pub m_LabelWidthRatio: f32,
            pub m_LabelExtraPadding: f32,
            pub m_LabelBaseMinWidth: f32,
            pub m_VisualInput: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub expressionEvaluated: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ExpressionEvaluator_Expression>>>,
            pub viewDataRestored: __il::Gc<crate::System::Action>,
            pub m_Value: TValueType,
            pub onValidateValue: __il::Gc<crate::System::Func_2<TValueType, TValueType>>,
            pub _dispatchMode_k__BackingField: crate::UnityEngine::UIElements::DispatchMode,
            pub _labelElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Label>,
            pub m_ShowMixedValue: bool,
            pub m_MixedValueLabel: __il::Gc<crate::UnityEngine::UIElements::Label>,
            pub m_SkipValidation: bool,
            pub m_CachedContextWidthElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_CachedInspectorElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _UnityEngine_UIElements_IEditableElement_editingStarted_k__BackingField: __il::Gc<crate::System::Action>,
            pub _UnityEngine_UIElements_IEditableElement_editingEnded_k__BackingField: __il::Gc<crate::System::Action>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BaseField_1+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<TValueType>;
        }
        methods {
            inst fn AlignLabel();
            inst fn ComputeTooltipRect() -> crate::UnityEngine::Rect;
            inst fn EndEditing(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(155) fn EqualsCurrentValue(value: TValueType) -> bool;
            virtual(8) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New_Il2CppString0(label: __il::Gc<__il::Il2CppString>);
            ctor fn New_VisualElement1(label: __il::Gc<__il::Il2CppString>, visualInput: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn OnAttachToPanel(e: __il::Gc<crate::UnityEngine::UIElements::AttachToPanelEvent>);
            inst fn OnCustomStyleResolved(evt: __il::Gc<crate::UnityEngine::UIElements::CustomStyleResolvedEvent>);
            inst fn OnDetachFromPanel(e: __il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>);
            inst fn OnInspectorFieldGeometryChanged(e: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            virtual(135) fn OnViewDataReady();
            virtual(156) fn RegisterEditingCallbacks();
            virtual(159) fn SetValueWithoutNotify(newValue: TValueType);
            inst fn StartEditing(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn UnityEngine_UIElements_IEditableElement_get_editingEnded() -> __il::Gc<crate::System::Action> = "UnityEngine.UIElements.IEditableElement.get_editingEnded";
            inst fn UnityEngine_UIElements_IEditableElement_get_editingStarted() -> __il::Gc<crate::System::Action> = "UnityEngine.UIElements.IEditableElement.get_editingStarted";
            virtual(157) fn UnregisterEditingCallbacks();
            virtual(158) fn UpdateMixedValueContent();
            inst fn ValidatedValue(value: TValueType) -> TValueType;
            inst fn _ctor_Il2CppString0(label: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_VisualElement1(label: __il::Gc<__il::Il2CppString>, visualInput: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = ".ctor";
            inst fn add_onValidateValue(value: __il::Gc<crate::System::Func_2<TValueType, TValueType>>);
            inst fn add_viewDataRestored(value: __il::Gc<crate::System::Action>);
            virtual(154) fn get_canSwitchToMixedValue() -> bool;
            inst fn get_dispatchMode() -> crate::UnityEngine::UIElements::DispatchMode;
            inst fn get_label() -> __il::Gc<__il::Il2CppString>;
            inst fn get_labelElement() -> __il::Gc<crate::UnityEngine::UIElements::Label>;
            inst fn get_mixedValueLabel() -> __il::Gc<crate::UnityEngine::UIElements::Label>;
            inst fn get_rawValue() -> TValueType;
            inst fn get_showMixedValue() -> bool;
            virtual(148) fn get_value() -> TValueType;
            inst fn get_visualInput() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn remove_onValidateValue(value: __il::Gc<crate::System::Func_2<TValueType, TValueType>>);
            inst fn remove_viewDataRestored(value: __il::Gc<crate::System::Action>);
            inst fn set_dispatchMode(value: crate::UnityEngine::UIElements::DispatchMode);
            inst fn set_label(value: __il::Gc<__il::Il2CppString>);
            inst fn set_labelElement(value: __il::Gc<crate::UnityEngine::UIElements::Label>);
            inst fn set_rawValue(value: TValueType);
            inst fn set_showMixedValue(value: bool);
            virtual(149) fn set_value(value: TValueType);
            inst fn set_visualInput(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseField_1+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseField`1/UxmlTraits", feature = "UnityEngine+UIElements+BaseField_1+UxmlTraits")]
    class BaseField_1_UxmlTraits<TValueType>: crate::UnityEngine::UIElements::BindableElement_UxmlTraits {
        fields {
            pub m_Label: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
