use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ListViewReorderableDragAndDropController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ListViewReorderableDragAndDropController", feature = "UnityEngine+UIElements+ListViewReorderableDragAndDropController")]
    class ListViewReorderableDragAndDropController: crate::UnityEngine::UIElements::BaseReorderableDragAndDropController {
        fields {
            pub m_ListView: __il::Gc<crate::UnityEngine::UIElements::BaseListView>,
        }
        methods {
            virtual(19) fn HandleDragAndDrop(args: __il::Gc<crate::UnityEngine::UIElements::IListDragAndDropArgs>) -> crate::UnityEngine::UIElements::DragVisualMode;
            ctor fn New(view: __il::Gc<crate::UnityEngine::UIElements::BaseListView>);
            virtual(20) fn OnDrop(args: __il::Gc<crate::UnityEngine::UIElements::IListDragAndDropArgs>);
            inst fn _ctor(view: __il::Gc<crate::UnityEngine::UIElements::BaseListView>) = ".ctor";
        }
    }
}
