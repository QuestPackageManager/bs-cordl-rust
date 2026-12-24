use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlTypeRestriction")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlTypeRestriction", feature = "UnityEngine+UIElements+UxmlTypeRestriction")]
    class UxmlTypeRestriction: __il::Il2CppObject, contract = UxmlTypeRestriction_Methods {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::UIElements::UxmlTypeRestriction>>,
        }
        methods {
            virtual(5) fn Equals(other: __il::Gc<crate::UnityEngine::UIElements::UxmlTypeRestriction>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
