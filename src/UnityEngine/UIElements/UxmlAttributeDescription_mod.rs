use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlAttributeDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlAttributeDescription", feature = "UnityEngine+UIElements+UxmlAttributeDescription")]
    class UxmlAttributeDescription: __il::Il2CppObject, contract = UxmlAttributeDescription_Methods {
        fields {
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub m_ObsoleteNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _type_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _typeNamespace_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _use_k__BackingField: crate::UnityEngine::UIElements::UxmlAttributeDescription_Use,
            pub _restriction_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UxmlTypeRestriction>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UxmlAttributeDescription+Use")]
            pub Use = crate::UnityEngine::UIElements::UxmlAttributeDescription_Use;
        }
        methods {
            inst fn GetValueFromBag<T>(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext, converterFunc: __il::Gc<crate::System::Func_3<__il::Gc<__il::Il2CppString>, T, T>>, defaultValue: T) -> T;
            ctor fn New();
            inst fn TryFindValueInAttributeOverrides(elementName: __il::Gc<__il::Il2CppString>, cc: crate::UnityEngine::UIElements::CreationContext, attributeOverrides: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TemplateAsset_AttributeOverride>>, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn TryGetAttributeOverrideValueFromBagAsString(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, sourceAsset: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>>) -> bool;
            inst fn TryGetValueFromBag<T>(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext, converterFunc: __il::Gc<crate::System::Func_3<__il::Gc<__il::Il2CppString>, T, T>>, defaultValue: T, value: __il::ByRefMut<T>) -> bool;
            inst fn TryGetValueFromBagAsString_ByRefMut1(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, sourceAsset: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>>) -> bool = "TryGetValueFromBagAsString";
            inst fn TryGetValueFromBagAsString_IUxmlAttributes_CreationContext_ByRefMut0(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool = "TryGetValueFromBagAsString";
            inst fn ValidateName() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_obsoleteNames(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>);
            inst fn set_restriction(value: __il::Gc<crate::UnityEngine::UIElements::UxmlTypeRestriction>);
            inst fn set_type(value: __il::Gc<__il::Il2CppString>);
            inst fn set_typeNamespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_use(value: crate::UnityEngine::UIElements::UxmlAttributeDescription_Use);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlAttributeDescription+Use")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlAttributeDescription/Use")]
    enum UxmlAttributeDescription_Use: i32 {
        None = 0i32,
        Optional = 1i32,
        Prohibited = 2i32,
        Required = 3i32,
    }
}
