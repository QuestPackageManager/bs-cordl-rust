use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+IRenderGraphResourcePool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "IRenderGraphResourcePool", feature = "UnityEngine+Rendering+RenderGraphModule+IRenderGraphResourcePool")]
    class IRenderGraphResourcePool: __il::Il2CppObject, contract = IRenderGraphResourcePool_Methods {
        fields {
            pub _IntraFrameMemoryAliasing_k__BackingField: bool,
        }
        methods {
            abstract(6) fn CheckFrameAllocation(onException: bool, frameIndex: i32);
            abstract(5) fn Cleanup();
            abstract(7) fn LogResources(logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>);
            ctor fn New();
            abstract(4) fn PurgeUnusedResources(currentFrameIndex: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_IntraFrameMemoryAliasing() -> bool;
            inst fn set_IntraFrameMemoryAliasing(value: bool);
        }
    }
}
