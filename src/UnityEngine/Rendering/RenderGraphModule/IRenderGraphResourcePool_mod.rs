use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+IRenderGraphResourcePool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "IRenderGraphResourcePool", feature = "UnityEngine+Rendering+RenderGraphModule+IRenderGraphResourcePool")]
    class IRenderGraphResourcePool: __il::Il2CppObject {
        methods {
            virtual(6) fn CheckFrameAllocation(onException: bool, frameIndex: i32);
            virtual(5) fn Cleanup();
            virtual(7) fn LogResources(logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>);
            ctor fn New();
            virtual(4) fn PurgeUnusedResources(currentFrameIndex: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
