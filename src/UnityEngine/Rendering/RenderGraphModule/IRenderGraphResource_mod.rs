use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+IRenderGraphResource")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "IRenderGraphResource", feature = "UnityEngine+Rendering+RenderGraphModule+IRenderGraphResource")]
    class IRenderGraphResource: __il::Il2CppObject {
        fields {
            pub imported: bool,
            pub shared: bool,
            pub sharedExplicitRelease: bool,
            pub requestFallBack: bool,
            pub writeCount: u32,
            pub readCount: u32,
            pub cachedHash: i32,
            pub transientPassIndex: i32,
            pub sharedResourceLastFrameUsed: i32,
        }
        methods {
            virtual(11) fn CreateGraphicsResource();
            virtual(10) fn CreatePooledGraphicsResource(frameIndex: i32, executionCount: i32);
            virtual(18) fn GetDescHashCode() -> i32;
            virtual(5) fn GetName() -> __il::Gc<__il::Il2CppString>;
            virtual(17) fn GetSortIndex() -> i32;
            virtual(8) fn IncrementReadCount();
            virtual(7) fn IncrementWriteCount() -> u32;
            virtual(6) fn IsCreated() -> bool;
            virtual(15) fn LogCreation(logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>);
            virtual(16) fn LogRelease(logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>);
            virtual(9) fn NeedsFallBack() -> bool;
            ctor fn New();
            virtual(14) fn ReleaseGraphicsResource();
            virtual(13) fn ReleasePooledGraphicsResource(frameIndex: i32, executionCount: i32);
            virtual(4) fn Reset(_cordl__: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResourcePool>);
            virtual(12) fn UpdateGraphicsResource();
            inst fn _ctor() = ".ctor";
        }
    }
}
