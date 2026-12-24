use crate::__cordl::prelude::*;
// The parent, `crate::UnityEngine::UIElements::BaseField_1<TValueType>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseCompositeField_3")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseCompositeField`3", feature = "UnityEngine+UIElements+BaseCompositeField_3")]
    class BaseCompositeField_3<TValueType, TField, TFieldValue>: crate::UnityEngine::UIElements::BaseField_1<TValueType>, parent_fields = 0x2d8 {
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
    }, contract = BaseCompositeField_3_Methods {
        implements {
            crate::UnityEngine::UIElements::IDelayedField,
        }
        fields {
            pub m_Fields: __il::Gc<crate::System::Collections::Generic::List_1<TField>>,
            pub m_ShouldUpdateDisplay: bool,
            pub m_ForceUpdateDisplay: bool,
            pub m_IsDelayed: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BaseCompositeField_3+FieldDescription")]
            pub FieldDescription = crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription<TValueType, TField, TFieldValue>;
        }
        methods {
            abstract(161) fn DescribeFields() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription<TValueType, TField, TFieldValue>>>;
            inst fn GetSpacer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            ctor fn New(label: __il::Gc<__il::Il2CppString>, fieldsByLine: i32);
            virtual(135) fn OnViewDataReady();
            virtual(159) fn SetValueWithoutNotify(newValue: TValueType);
            inst fn UpdateDisplay();
            virtual(158) fn UpdateMixedValueContent();
            inst fn _ctor(label: __il::Gc<__il::Il2CppString>, fieldsByLine: i32) = ".ctor";
            inst fn get_fields() -> __il::Gc<crate::System::Collections::Generic::List_1<TField>>;
            inst fn get_isDelayed() -> bool;
            inst fn set_isDelayed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseCompositeField_3+FieldDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseCompositeField`3/FieldDescription", feature = "UnityEngine+UIElements+BaseCompositeField_3+FieldDescription")]
    struct BaseCompositeField_3_FieldDescription<TValueType, TField, TFieldValue> {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub ussName: __il::Gc<__il::Il2CppString>,
            pub read: __il::Gc<crate::System::Func_2<TValueType, TFieldValue>>,
            pub write: __il::Gc<crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription_WriteDelegate<TValueType, TField, TFieldValue>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BaseCompositeField_3+FieldDescription+WriteDelegate")]
            pub WriteDelegate = crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription_WriteDelegate<TValueType, TField, TFieldValue>;
        }
        methods {
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, ussName: __il::Gc<__il::Il2CppString>, read: __il::Gc<crate::System::Func_2<TValueType, TFieldValue>>, write: __il::Gc<crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription_WriteDelegate<TValueType, TField, TFieldValue>>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+BaseCompositeField_3+FieldDescription+WriteDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseCompositeField`3/FieldDescription/WriteDelegate", feature = "UnityEngine+UIElements+BaseCompositeField_3+FieldDescription+WriteDelegate")]
    class BaseCompositeField_3_FieldDescription_WriteDelegate<TValueType, TField, TFieldValue>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(val: __il::ByRefMut<TValueType>, fieldValue: TFieldValue);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
