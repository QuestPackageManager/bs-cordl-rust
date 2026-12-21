use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyNameCollection")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyNameCollection", feature = "UnityEngine+UIElements+StylePropertyNameCollection")]
    struct StylePropertyNameCollection {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::StylePropertyName>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub propertiesList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StylePropertyName>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+StylePropertyNameCollection+Enumerator")]
            pub Enumerator = crate::UnityEngine::UIElements::StylePropertyNameCollection_Enumerator;
        }
        methods {
            inst fn GetEnumerator() -> crate::UnityEngine::UIElements::StylePropertyNameCollection_Enumerator;
            inst fn System_Collections_Generic_IEnumerable_UnityEngine_UIElements_StylePropertyName__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::UIElements::StylePropertyName>> = "System.Collections.Generic.IEnumerable<UnityEngine.UIElements.StylePropertyName>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(list: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StylePropertyName>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StylePropertyNameCollection+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StylePropertyNameCollection/Enumerator", feature = "UnityEngine+UIElements+StylePropertyNameCollection+Enumerator")]
    struct StylePropertyNameCollection_Enumerator {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::UIElements::StylePropertyName>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Enumerator: crate::System::Collections::Generic::List_1_Enumerator<crate::UnityEngine::UIElements::StylePropertyName>,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(enumerator: crate::System::Collections::Generic::List_1_Enumerator<crate::UnityEngine::UIElements::StylePropertyName>) = ".ctor";
            inst fn get_Current() -> crate::UnityEngine::UIElements::StylePropertyName;
        }
    }
}
