use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseCompositeField_3")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseCompositeField`3", feature = "UnityEngine+UIElements+BaseCompositeField_3")]
    class BaseCompositeField_3<TValueType, TField, TFieldValue>: crate::UnityEngine::UIElements::BaseField_1<TValueType> {
        fields {
            pub m_Fields: __il::Gc<crate::System::Collections::Generic::List_1<TField>>,
            pub m_ShouldUpdateDisplay: bool,
            pub m_ForceUpdateDisplay: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BaseCompositeField_3+FieldDescription")]
            pub FieldDescription = crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription<TValueType, TField, TFieldValue>;
        }
        methods {
            virtual(154) fn DescribeFields() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::BaseCompositeField_3_FieldDescription<TValueType, TField, TFieldValue>>>;
            inst fn GetSpacer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            ctor fn New(label: __il::Gc<__il::Il2CppString>, fieldsByLine: i32);
            virtual(132) fn OnViewDataReady();
            virtual(153) fn SetValueWithoutNotify(newValue: TValueType);
            inst fn UpdateDisplay();
            virtual(152) fn UpdateMixedValueContent();
            inst fn _ctor(label: __il::Gc<__il::Il2CppString>, fieldsByLine: i32) = ".ctor";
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
