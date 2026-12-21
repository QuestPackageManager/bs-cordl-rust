use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+TexturePool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "TexturePool", feature = "UnityEngine+Rendering+RenderGraphModule+TexturePool")]
    class TexturePool: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourcePool_1<__il::Gc<crate::UnityEngine::Rendering::RTHandle>> {
        methods {
            virtual(9) fn GetResourceName(res: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>) -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn GetResourceSize(res: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>) -> i64;
            virtual(11) fn GetResourceTypeName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn GetSortIndex(res: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) -> i32;
            ctor fn New();
            virtual(8) fn ReleaseInternalResource(res: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn _ctor() = ".ctor";
        }
    }
}
