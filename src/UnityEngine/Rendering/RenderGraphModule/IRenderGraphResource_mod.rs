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
            pub forceRelease: bool,
            pub writeCount: u32,
            pub readCount: u32,
            pub cachedHash: i32,
            pub transientPassIndex: i32,
            pub sharedResourceLastFrameUsed: i32,
            pub version: i32,
        }
        methods {
            virtual(12) fn CreateGraphicsResource();
            virtual(11) fn CreatePooledGraphicsResource();
            virtual(19) fn GetDescHashCode() -> i32;
            virtual(5) fn GetName() -> __il::Gc<__il::Il2CppString>;
            virtual(18) fn GetSortIndex() -> i32;
            virtual(8) fn IncrementReadCount();
            virtual(7) fn IncrementWriteCount();
            virtual(6) fn IsCreated() -> bool;
            virtual(16) fn LogCreation(logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>);
            virtual(17) fn LogRelease(logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>);
            virtual(10) fn NeedsFallBack() -> bool;
            ctor fn New();
            virtual(9) fn NewVersion() -> i32;
            virtual(15) fn ReleaseGraphicsResource();
            virtual(14) fn ReleasePooledGraphicsResource(frameIndex: i32);
            virtual(4) fn Reset(_cordl__: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResourcePool>);
            virtual(13) fn UpdateGraphicsResource();
            inst fn _ctor() = ".ctor";
        }
    }
}
