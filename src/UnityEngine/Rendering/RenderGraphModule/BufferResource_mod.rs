use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+BufferResource")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "BufferResource", feature = "UnityEngine+Rendering+RenderGraphModule+BufferResource")]
    class BufferResource: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResource_2<crate::UnityEngine::Rendering::RenderGraphModule::BufferDesc, __il::Gc<crate::UnityEngine::GraphicsBuffer>> {
        methods {
            virtual(11) fn CreateGraphicsResource();
            virtual(18) fn GetDescHashCode() -> i32;
            virtual(5) fn GetName() -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn LogCreation(logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>);
            virtual(16) fn LogRelease(logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>);
            ctor fn New();
            virtual(14) fn ReleaseGraphicsResource();
            virtual(12) fn UpdateGraphicsResource();
            inst fn _ctor() = ".ctor";
        }
    }
}
