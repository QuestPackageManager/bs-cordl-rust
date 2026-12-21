use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+CanvasUpdateRegistry")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "CanvasUpdateRegistry", feature = "UnityEngine+UI+CanvasUpdateRegistry")]
    class CanvasUpdateRegistry: __il::Il2CppObject {
        fields {
            pub m_PerformingLayoutUpdate: bool,
            pub m_PerformingGraphicUpdate: bool,
            pub m_CanvasUpdateProfilerStrings: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_LayoutRebuildQueue: __il::Gc<crate::UnityEngine::UI::Collections::IndexedSet_1<__il::Gc<crate::UnityEngine::UI::ICanvasElement>>>,
            pub m_GraphicRebuildQueue: __il::Gc<crate::UnityEngine::UI::Collections::IndexedSet_1<__il::Gc<crate::UnityEngine::UI::ICanvasElement>>>,
        }
        consts {
            m_CullingUpdateProfilerString: &'static str = "ClipperRegistry.Cull";
        }
        methods {
            inst fn CleanInvalidItems();
            static fn DisableCanvasElementForRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            inst fn InternalDisableCanvasElementForGraphicRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            inst fn InternalDisableCanvasElementForLayoutRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            inst fn InternalRegisterCanvasElementForGraphicRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>) -> bool;
            inst fn InternalRegisterCanvasElementForLayoutRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>) -> bool;
            inst fn InternalUnRegisterCanvasElementForGraphicRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            inst fn InternalUnRegisterCanvasElementForLayoutRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            static fn IsRebuildingGraphics() -> bool;
            static fn IsRebuildingLayout() -> bool;
            ctor fn New();
            inst fn ObjectValidForUpdate(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>) -> bool;
            static fn ParentCount(child: __il::Gc<crate::UnityEngine::Transform>) -> i32;
            inst fn PerformUpdate();
            static fn RegisterCanvasElementForGraphicRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            static fn RegisterCanvasElementForLayoutRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            static fn SortLayoutList(x: __il::Gc<crate::UnityEngine::UI::ICanvasElement>, y: __il::Gc<crate::UnityEngine::UI::ICanvasElement>) -> i32;
            static fn TryRegisterCanvasElementForGraphicRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>) -> bool;
            static fn TryRegisterCanvasElementForLayoutRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>) -> bool;
            static fn UnRegisterCanvasElementForRebuild(element: __il::Gc<crate::UnityEngine::UI::ICanvasElement>);
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::UnityEngine::UI::CanvasUpdateRegistry>;
        }
    }
}
