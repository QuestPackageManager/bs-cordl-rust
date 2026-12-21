use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Internal+AutoCompletePathVisitor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "AutoCompletePathVisitor", feature = "UnityEngine+UIElements+Internal+AutoCompletePathVisitor")]
    class AutoCompletePathVisitor: __il::Il2CppObject {
        implements {
            crate::Unity::Properties::IListPropertyVisitor,
            crate::Unity::Properties::IPropertyBagVisitor,
            crate::Unity::Properties::IPropertyVisitor,
            crate::Unity::Properties::ITypeVisitor,
        }
        fields {
            pub m_VisitContext: __il::Gc<crate::UnityEngine::UIElements::Internal::AutoCompletePathVisitor_VisitContext>,
            pub _maxDepth_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Internal+AutoCompletePathVisitor+InspectedTypeScope_1")]
            pub InspectedTypeScope_1<TContainer> = crate::UnityEngine::UIElements::Internal::AutoCompletePathVisitor_InspectedTypeScope_1<TContainer>;
            #[cfg(feature = "UnityEngine+UIElements+Internal+AutoCompletePathVisitor+VisitContext")]
            pub VisitContext = crate::UnityEngine::UIElements::Internal::AutoCompletePathVisitor_VisitContext;
            #[cfg(feature = "UnityEngine+UIElements+Internal+AutoCompletePathVisitor+VisitedPropertyScope")]
            pub VisitedPropertyScope = crate::UnityEngine::UIElements::Internal::AutoCompletePathVisitor_VisitedPropertyScope;
        }
        methods {
            inst fn HasReachedEnd(containerType: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            inst fn Reset();
            inst fn Unity_Properties_IListPropertyVisitor_Visit<TContainer, TList, TElement>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TList>>, container: __il::ByRefMut<TContainer>, list: __il::ByRefMut<TList>) = "Unity.Properties.IListPropertyVisitor.Visit";
            inst fn Unity_Properties_IPropertyBagVisitor_Visit<TContainer>(properties: __il::Gc<crate::Unity::Properties::IPropertyBag_1<TContainer>>, container: __il::ByRefMut<TContainer>) = "Unity.Properties.IPropertyBagVisitor.Visit";
            inst fn Unity_Properties_IPropertyVisitor_Visit<TContainer, TValue>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TValue>>, container: __il::ByRefMut<TContainer>) = "Unity.Properties.IPropertyVisitor.Visit";
            inst fn Unity_Properties_ITypeVisitor_Visit<TContainer>() = "Unity.Properties.ITypeVisitor.Visit";
            inst fn VisitPropertyType(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor() = ".ctor";
            inst fn get_maxDepth() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Internal+AutoCompletePathVisitor+InspectedTypeScope_1"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "AutoCompletePathVisitor/InspectedTypeScope`1", feature = "UnityEngine+UIElements+Internal+AutoCompletePathVisitor+InspectedTypeScope_1")]
    struct AutoCompletePathVisitor_InspectedTypeScope_1<TContainer> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_VisitContext: __il::Gc<crate::UnityEngine::UIElements::Internal::AutoCompletePathVisitor_VisitContext>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(context: __il::Gc<crate::UnityEngine::UIElements::Internal::AutoCompletePathVisitor_VisitContext>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Internal+AutoCompletePathVisitor+VisitContext")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "AutoCompletePathVisitor/VisitContext", feature = "UnityEngine+UIElements+Internal+AutoCompletePathVisitor+VisitContext")]
    class AutoCompletePathVisitor_VisitContext: __il::Il2CppObject {
        fields {
            pub _propertyPathInfos_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::PropertyPathInfo>>,
            pub _types_k__BackingField: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Type>>>,
            pub _current_k__BackingField: crate::Unity::Properties::PropertyPath,
            pub _currentDepth_k__BackingField: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_current() -> crate::Unity::Properties::PropertyPath;
            inst fn get_currentDepth() -> i32;
            inst fn get_propertyPathInfos() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::PropertyPathInfo>>;
            inst fn get_types() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Type>>>;
            inst fn set_current(value: crate::Unity::Properties::PropertyPath);
            inst fn set_currentDepth(value: i32);
            inst fn set_propertyPathInfos(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::PropertyPathInfo>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Internal+AutoCompletePathVisitor+VisitedPropertyScope"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "AutoCompletePathVisitor/VisitedPropertyScope", feature = "UnityEngine+UIElements+Internal+AutoCompletePathVisitor+VisitedPropertyScope")]
    struct AutoCompletePathVisitor_VisitedPropertyScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_VisitContext: __il::Gc<crate::UnityEngine::UIElements::Internal::AutoCompletePathVisitor_VisitContext>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor_IProperty0(context: __il::Gc<crate::UnityEngine::UIElements::Internal::AutoCompletePathVisitor_VisitContext>, property: __il::Gc<crate::Unity::Properties::IProperty>) = ".ctor";
            inst fn _ctor_i32_Type1(context: __il::Gc<crate::UnityEngine::UIElements::Internal::AutoCompletePathVisitor_VisitContext>, index: i32, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
