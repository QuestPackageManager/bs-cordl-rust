use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+TextureResource")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "TextureResource", feature = "UnityEngine+Rendering+RenderGraphModule+TextureResource")]
    class TextureResource: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResource_2<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc, __il::Gc<crate::UnityEngine::Rendering::RTHandle>> {
        methods {
            virtual(12) fn CreateGraphicsResource();
            virtual(19) fn GetDescHashCode() -> i32;
            virtual(5) fn GetName() -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn LogCreation(logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>);
            virtual(17) fn LogRelease(logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>);
            ctor fn New();
            virtual(15) fn ReleaseGraphicsResource();
            virtual(13) fn UpdateGraphicsResource();
            inst fn _ctor() = ".ctor";
        }
    }
}
