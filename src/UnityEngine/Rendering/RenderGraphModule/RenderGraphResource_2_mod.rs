use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphResource_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphResource`2", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphResource_2")]
    class RenderGraphResource_2<DescType, ResType>: crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResource {
        fields {
            pub desc: DescType,
            pub validDesc: bool,
            pub graphicsResource: ResType,
            pub m_Pool: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourcePool_1<ResType>>,
        }
        methods {
            virtual(11) fn CreatePooledGraphicsResource();
            virtual(6) fn IsCreated() -> bool;
            ctor fn New();
            virtual(15) fn ReleaseGraphicsResource();
            virtual(14) fn ReleasePooledGraphicsResource(frameIndex: i32);
            virtual(4) fn Reset(pool: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRenderGraphResourcePool>);
            inst fn _ctor() = ".ctor";
        }
    }
}
