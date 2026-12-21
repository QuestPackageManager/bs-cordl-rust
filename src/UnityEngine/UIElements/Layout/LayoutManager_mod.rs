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
            pub m_NodesToFree: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1<crate::UnityEngine::UIElements::Layout::LayoutHandle>>,
            pub m_DefaultConfig: crate::UnityEngine::UIElements::Layout::LayoutHandle,
            pub m_ManagedMeasureFunctions: __il::Gc<crate::UnityEngine::UIElements::Layout::ManagedObjectStore_1<__il::Gc<crate::UnityEngine::UIElements::Layout::LayoutMeasureFunction>>>,
            pub m_ManagedBaselineFunctions: __il::Gc<crate::UnityEngine::UIElements::Layout::ManagedObjectStore_1<__il::Gc<crate::UnityEngine::UIElements::Layout::LayoutBaselineFunction>>>,
            pub m_ManagedOwners: __il::Gc<crate::UnityEngine::UIElements::Layout::ManagedObjectStore_1<crate::System::Runtime::InteropServices::GCHandle>>,
            pub m_CollectMarker: crate::Unity::Profiling::ProfilerMarker,
            pub m_HighMark: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutManager+SharedManagerState")]
            pub SharedManagerState = crate::UnityEngine::UIElements::Layout::LayoutManager_SharedManagerState;
        }
        methods {
            inst fn Collect();
            inst fn CreateConfig() -> crate::UnityEngine::UIElements::Layout::LayoutConfig;
            inst fn CreateNode() -> crate::UnityEngine::UIElements::Layout::LayoutNode;
            inst fn CreateNodeInternal(configHandle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> crate::UnityEngine::UIElements::Layout::LayoutNode;
            inst fn DestroyConfig(config: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutConfig>);
            inst fn Dispose();
            inst fn EnqueueNodeForRecycling(node: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutNode>);
            inst fn FreeNode(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle);
            inst fn GetAccess() -> crate::UnityEngine::UIElements::Layout::LayoutDataAccess;
            inst fn GetBaselineFunction(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutBaselineFunction>;
            inst fn GetDefaultConfig() -> crate::UnityEngine::UIElements::Layout::LayoutConfig;
            static fn GetManager(index: i32) -> __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutManager>;
            inst fn GetMeasureFunction(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutMeasureFunction>;
            inst fn GetOwner(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            static fn Initialize();
            ctor fn New_Allocator0(allocator: crate::Unity::Collections::Allocator);
            ctor fn New_i32_1(allocator: crate::Unity::Collections::Allocator, initialNodeCapacity: i32);
            inst fn SetMeasureFunction(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle, value: __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutMeasureFunction>);
            inst fn SetOwner(handle: crate::UnityEngine::UIElements::Layout::LayoutHandle, value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn Shutdown();
            inst fn TryRecycleNodes();
            inst fn TryRecycleSingleNode();
            inst fn _ctor_Allocator0(allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_i32_1(allocator: crate::Unity::Collections::Allocator, initialNodeCapacity: i32) = ".ctor";
            static fn get_DefaultCapacity() -> i32;
            static fn get_IsSharedManagerCreated() -> bool;
            static fn get_SharedManager() -> __il::Gc<crate::UnityEngine::UIElements::Layout::LayoutManager>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutManager+SharedManagerState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutManager/SharedManagerState")]
    enum LayoutManager_SharedManagerState: i32 {
        Initialized = 1i32,
        Shutdown = 2i32,
        Uninitialized = 0i32,
    }
}
