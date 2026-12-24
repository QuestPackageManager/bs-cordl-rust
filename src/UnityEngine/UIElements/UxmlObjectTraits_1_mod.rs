use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlObjectTraits_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlObjectTraits`1", feature = "UnityEngine+UIElements+UxmlObjectTraits_1")]
    class UxmlObjectTraits_1<T>: crate::UnityEngine::UIElements::BaseUxmlTraits, contract = UxmlObjectTraits_1_Methods {
        methods {
            virtual(4) fn Init(obj: __il::ByRefMut<T>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
