use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlEnumeration")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlEnumeration", feature = "UnityEngine+UIElements+UxmlEnumeration")]
    class UxmlEnumeration: crate::UnityEngine::UIElements::UxmlTypeRestriction {
        fields {
            pub m_Values: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(5) fn Equals(other: __il::Gc<crate::UnityEngine::UIElements::UxmlTypeRestriction>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_values() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn set_values(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
