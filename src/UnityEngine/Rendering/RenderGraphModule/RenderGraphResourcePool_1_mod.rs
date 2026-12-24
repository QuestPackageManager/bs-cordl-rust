use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphResourcePool_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphResourcePool`1", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphResourcePool_1")]
    class RenderGraphResourcePool_1<Type>: crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResourcePool, contract = RenderGraphResourcePool_1_Methods {
        fields {
            pub m_ResourcePool: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::SortedList_2<i32, crate::UnityEngine::Rendering::RenderGraphModule::PooledResourceEntry_1<Type>>>>>,
            pub m_FrameAllocatedResources: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<i32, Type>>>,
        }
        consts {
            kStaleResourceLifetime: i32 = 10i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphResourcePool_1+ResourceLogInfo")]
            pub ResourceLogInfo = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourcePool_1_ResourceLogInfo<Type>;
        }
        methods {
            virtual(6) fn CheckFrameAllocation(onException: bool, frameIndex: i32);
            virtual(5) fn Cleanup();
            inst fn GetMemorySizeInMB() -> f32;
            inst fn GetNumResourcesAvailable() -> i32;
            abstract(9) fn GetResourceName(res: __il::ByRef<Type>) -> __il::Gc<__il::Il2CppString>;
            abstract(10) fn GetResourceSize(res: __il::ByRef<Type>) -> i64;
            abstract(11) fn GetResourceTypeName() -> __il::Gc<__il::Il2CppString>;
            abstract(12) fn GetSortIndex(res: Type) -> i32;
            virtual(7) fn LogResources(logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>);
            ctor fn New();
            virtual(4) fn PurgeUnusedResources(currentFrameIndex: i32);
            inst fn RegisterFrameAllocation(hash: i32, value: Type);
            abstract(8) fn ReleaseInternalResource(res: Type);
            inst fn ReleaseResource(hash: i32, resource: Type, currentFrameIndex: i32, currentExecutionCount: i32);
            inst fn TryGetResource(hashCode: i32, resource: __il::ByRefMut<Type>, currentFrameIndex: i32, currentExecutionCount: i32) -> bool;
            inst fn UnregisterFrameAllocation(hash: i32, value: Type);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphResourcePool_1+ResourceLogInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphResourcePool`1/ResourceLogInfo", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphResourcePool_1+ResourceLogInfo")]
    struct RenderGraphResourcePool_1_ResourceLogInfo<Type> {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub _cordl_size: i64,
        }
    }
}
