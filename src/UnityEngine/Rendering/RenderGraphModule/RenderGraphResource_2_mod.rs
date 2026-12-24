use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphResource_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphResource`2", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphResource_2")]
    class RenderGraphResource_2<DescType, ResType>: crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResource, contract = RenderGraphResource_2_Methods {
        fields {
            pub desc: DescType,
            pub validDesc: bool,
            pub graphicsResource: ResType,
            pub m_Pool: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourcePool_1<ResType>>,
        }
        methods {
            virtual(10) fn CreatePooledGraphicsResource(frameIndex: i32, executionCount: i32);
            virtual(6) fn IsCreated() -> bool;
            ctor fn New();
            virtual(14) fn ReleaseGraphicsResource();
            virtual(13) fn ReleasePooledGraphicsResource(frameIndex: i32, executionCount: i32);
            virtual(4) fn Reset(pool: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResourcePool>);
            inst fn _ctor() = ".ctor";
        }
    }
}
