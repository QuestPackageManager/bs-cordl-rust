use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseFieldMouseDragger")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseFieldMouseDragger", feature = "UnityEngine+UIElements+BaseFieldMouseDragger")]
    class BaseFieldMouseDragger: __il::Il2CppObject, contract = BaseFieldMouseDragger_Methods {
        methods {
            ctor fn New();
            abstract(4) fn SetDragZone_Rect1(dragElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, hotZone: crate::UnityEngine::Rect) = "SetDragZone";
            inst fn SetDragZone_VisualElement0(dragElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = "SetDragZone";
            inst fn _ctor() = ".ctor";
        }
    }
}
