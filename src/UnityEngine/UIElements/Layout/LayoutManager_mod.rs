use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutManager", feature = "UnityEngine+UIElements+Layout+LayoutManager")]
    class LayoutManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Index: i32,
            pub m_Nodes: crate::UnityEngine::UIElements::Layout::LayoutDataStore,
            pub m_Configs: crate::UnityEngine::UIElements::Layout::LayoutDataStore,
            pub m_SyncRoot: __il::Gc<__il::Il2CppObject>,
            pub m_NodesToFree: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::UIElements::Layout::LayoutHandle>>,
            pub m_DefaultConfig: crate::UnityEngine::UIElements::Layout::LayoutHandle,
            pub m_ManagedMeasureFunctions: __il::Gc<crate::UnityEngine::UIElements::Layout::ManagedObjectStore_1<__il::Gc<crate::UnityEngine::UIElements::Layout::LayoutMeasureFunction>>>,
            pub m_ManagedBaselineFunctions: __il::Gc<crate::UnityEngine::UIElements::Layout::ManagedObjectStore_1<__il::Gc<crate::UnityEngine::UIElements::Layout::LayoutBaselineFunction>>>,
            pub m_ManagedOwners: __il::Gc<crate::UnityEngine::UIElements::Layout::ManagedObjectStore_1<__il::Gc<crate::System::WeakReference_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>>>,
            pub m_HighMark: i32,
        }
        methods {
            inst fn CreateConfig() -> crate::UnityEngine::UIElements::Layout::LayoutConfig;
            inst fn CreateNode() -> crate::UnityEngine::UIElements::Layout::LayoutNode;
            inst fn CreateNodeInternal(configHandle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> crate::UnityEngine::UIElements::Layout::LayoutNode;
            inst fn DestroyConfig(config: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutConfig>);
            inst fn DestroyNode(node: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutNode>);
            inst fn Dispose();
            inst fn FreeNode(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle);
            inst fn GetAccess() -> crate::UnityEngine::UIElements::Layout::LayoutDataAccess;
            inst fn GetBaselineFunction(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutBaselineFunction>;
            inst fn GetDefaultConfig() -> crate::UnityEngine::UIElements::Layout::LayoutConfig;
            static fn GetManager(index: i32) -> __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutManager>;
            inst fn GetMeasureFunction(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutMeasureFunction>;
            inst fn GetOwner(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            static fn Initialize();
            ctor fn New(allocator: crate::Unity::Collections::Allocator);
            inst fn SetMeasureFunction(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle, value: __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutMeasureFunction>);
            inst fn SetOwner(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle, value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn Shutdown();
            inst fn TryFreeNodes();
            inst fn _ctor(allocator: crate::Unity::Collections::Allocator) = ".ctor";
            static fn get_SharedManager() -> __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutManager>;
        }
    }
}
