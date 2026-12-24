use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ICollectionDragAndDropController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ICollectionDragAndDropController", feature = "UnityEngine+UIElements+ICollectionDragAndDropController")]
    interface ICollectionDragAndDropController, contract = ICollectionDragAndDropController_Methods {
        implements {
            crate::UnityEngine::UIElements::IDragAndDropController_1<__il::Gc<crate::UnityEngine::UIElements::IListDragAndDropArgs>>,
            crate::UnityEngine::UIElements::IReorderable,
        }
    }
}
