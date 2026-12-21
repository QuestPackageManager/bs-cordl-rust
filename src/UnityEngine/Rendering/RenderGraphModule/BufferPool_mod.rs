use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+BufferPool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "BufferPool", feature = "UnityEngine+Rendering+RenderGraphModule+BufferPool")]
    class BufferPool: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourcePool_1<__il::Gc<crate::UnityEngine::GraphicsBuffer>> {
        methods {
            virtual(9) fn GetResourceName(res: __il::ByRef<__il::Gc<crate::UnityEngine::GraphicsBuffer>>) -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn GetResourceSize(res: __il::ByRef<__il::Gc<crate::UnityEngine::GraphicsBuffer>>) -> i64;
            virtual(11) fn GetResourceTypeName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn GetSortIndex(res: __il::Gc<crate::UnityEngine::GraphicsBuffer>) -> i32;
            ctor fn New();
            virtual(8) fn ReleaseInternalResource(res: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
