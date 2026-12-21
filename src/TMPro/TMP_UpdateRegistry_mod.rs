use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_UpdateRegistry")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_UpdateRegistry", feature = "TMPro+TMP_UpdateRegistry")]
    class TMP_UpdateRegistry: __il::Il2CppObject {
        fields {
            pub m_LayoutRebuildQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::ICanvasElement>>>,
            pub m_LayoutQueueLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub m_GraphicRebuildQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::ICanvasElement>>>,
            pub m_GraphicQueueLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
        }
        methods {
            inst fn InternalRegisterCanvasElementForGraphicRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>) -> bool;
            inst fn InternalRegisterCanvasElementForLayoutRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>) -> bool;
            inst fn InternalUnRegisterCanvasElementForGraphicRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            inst fn InternalUnRegisterCanvasElementForLayoutRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            ctor fn New();
            inst fn PerformUpdateForCanvasRendererObjects();
            inst fn PerformUpdateForMeshRendererObjects();
            static fn RegisterCanvasElementForGraphicRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            static fn RegisterCanvasElementForLayoutRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            static fn UnRegisterCanvasElementForRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::TMPro::TMP_UpdateRegistry>;
        }
    }
}
