use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EnumField")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EnumField", feature = "UnityEngine+UIElements+EnumField")]
    class EnumField: crate::UnityEngine::UIElements::BaseField_1<__il::Gc<crate::System::Enum>> {
        fields {
            pub m_EnumType: __il::Gc<crate::System::Type>,
            pub m_IncludeObsoleteValues: bool,
            pub m_TextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub m_ArrowElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_EnumData: crate::UnityEngine::EnumData,
            pub createMenuCallback: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::AbstractGenericMenu>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+EnumField+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::EnumField_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+EnumField+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::EnumField_UxmlTraits;
        }
        methods {
            inst fn ChangeValueFromMenu(menuItem: __il::Gc<__il::Il2CppObject>);
            inst fn ContainsPointer(pointerId: i32) -> bool;
            inst fn Init_Enum0(defaultValue: __il::Gc<crate::System::Enum>) = "Init";
            inst fn Init__cordl_bool1(defaultValue: __il::Gc<crate::System::Enum>, includeObsoleteValues: bool) = "Init";
            inst fn Initialize(defaultValue: __il::Gc<crate::System::Enum>);
            ctor fn New_0();
            ctor fn New_Il2CppString_Enum1(label: __il::Gc<__il::Il2CppString>, defaultValue: __il::Gc<crate::System::Enum>);
            inst fn OnNavigationSubmit(evt: __il::Gc<crate::UnityEngine::UIElements::NavigationSubmitEvent>);
            inst fn OnPointerDownEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn OnPointerMoveEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn PopulateDataFromType(enumType: __il::Gc<crate::System::Type>);
            inst fn ProcessPointerDown<T>(evt: __il::Gc<crate::UnityEngine::UIElements::PointerEventBase_1<T>>);
            virtual(159) fn SetValueWithoutNotify(newValue: __il::Gc<crate::System::Enum>);
            inst fn ShowMenu();
            virtual(158) fn UpdateMixedValueContent();
            inst fn UpdateValueLabel(value: __il::Gc<crate::System::Enum>);
            inst fn _ShowMenu_b__42_0(contentView: __il::Gc<__il::Il2CppObject>) = "<ShowMenu>b__42_0";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Enum1(label: __il::Gc<__il::Il2CppString>, defaultValue: __il::Gc<crate::System::Enum>) = ".ctor";
            inst fn get_includeObsoleteValues() -> bool;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EnumField+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EnumField/UxmlFactory", feature = "UnityEngine+UIElements+EnumField+UxmlFactory")]
    class EnumField_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::EnumField>, __il::Gc<crate::UnityEngine::UIElements::EnumField_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EnumField+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EnumField/UxmlTraits", feature = "UnityEngine+UIElements+EnumField+UxmlTraits")]
    class EnumField_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<__il::Gc<crate::System::Enum>> {
        fields {
            pub m_Type: __il::Gc<crate::UnityEngine::UIElements::UxmlTypeAttributeDescription_1<__il::Gc<crate::System::Enum>>>,
            pub m_Value: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_IncludeObsoleteValues: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
