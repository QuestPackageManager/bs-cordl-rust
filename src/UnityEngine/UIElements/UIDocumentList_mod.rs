use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIDocumentList")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIDocumentList", feature = "UnityEngine+UIElements+UIDocumentList")]
    class UIDocumentList: __il::Il2CppObject {
        fields {
            pub m_AttachedUIDocuments: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIDocument>>>,
        }
        methods {
            inst fn AddToListAndToVisualTree(uiDocument: __il::Gc<crate::UnityEngine::UIElements::UIDocument>, visualTree: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ignoreContentContainer: bool, firstInsertIndex: i32);
            ctor fn New();
            inst fn RemoveFromListAndFromVisualTree(uiDocument: __il::Gc<crate::UnityEngine::UIElements::UIDocument>);
            inst fn _ctor() = ".ctor";
        }
    }
}
