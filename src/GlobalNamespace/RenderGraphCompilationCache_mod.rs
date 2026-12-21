use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RenderGraphCompilationCache")]
cordl_type! {
    #[il2cpp("", "RenderGraphCompilationCache", feature = "RenderGraphCompilationCache")]
    class RenderGraphCompilationCache: __il::Il2CppObject {
        fields {
            pub m_HashEntries: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::GlobalNamespace::RenderGraphCompilationCache_HashEntry_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledGraph>>>>,
            pub m_NativeHashEntries: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::GlobalNamespace::RenderGraphCompilationCache_HashEntry_1<__il::Gc<__il::Il2CppObject>>>>,
            pub m_CompiledGraphPool: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledGraph>>>,
            pub m_NativeCompiledGraphPool: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<__il::Il2CppObject>>>,
        }
        consts {
            k_CachedGraphCount: i32 = 20i32;
        }
        types {
            #[cfg(feature = "RenderGraphCompilationCache+HashEntry_1")]
            pub HashEntry_1<T> = crate::GlobalNamespace::RenderGraphCompilationCache_HashEntry_1<T>;
        }
        methods {
            inst fn Cleanup();
            inst fn Clear();
            inst fn GetCompilationCache_DynamicArray_1_Stack_1_DynamicArray_1_SortComparer0<T>(hash: i32, frameIndex: i32, outGraph: __il::ByRefMut<T>, hashEntries: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::GlobalNamespace::RenderGraphCompilationCache_HashEntry_1<T>>>, pool: __il::Gc<crate::System::Collections::Generic::Stack_1<T>>, comparer: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1_SortComparer<crate::GlobalNamespace::RenderGraphCompilationCache_HashEntry_1<T>>>) -> bool = "GetCompilationCache";
            inst fn GetCompilationCache_i32_i32_ByRefMut1(hash: i32, frameIndex: i32, outGraph: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledGraph>>) -> bool = "GetCompilationCache";
            inst fn GetCompilationCache_i32_i32_ByRefMut2(hash: i32, frameIndex: i32, outGraph: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool = "GetCompilationCache";
            static fn HashEntryComparer<T>(a: crate::GlobalNamespace::RenderGraphCompilationCache_HashEntry_1<T>, b: crate::GlobalNamespace::RenderGraphCompilationCache_HashEntry_1<T>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_RenderGraphCompilationCache+HashEntry_1")]
cordl_type! {
    #[il2cpp("", "RenderGraphCompilationCache/HashEntry`1", feature = "RenderGraphCompilationCache+HashEntry_1")]
    struct RenderGraphCompilationCache_HashEntry_1<T> {
        fields {
            pub hash: i32,
            pub lastFrameUsed: i32,
            pub compiledGraph: T,
        }
    }
}
