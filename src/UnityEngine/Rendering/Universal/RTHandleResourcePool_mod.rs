use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RTHandleResourcePool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RTHandleResourcePool", feature = "UnityEngine+Rendering+Universal+RTHandleResourcePool")]
    class RTHandleResourcePool: __il::Il2CppObject {
        fields {
            pub m_ResourcePool: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::SortedList_2<i32, crate::System::ValueTuple_2<__il::Gc<crate::UnityEngine::Rendering::RTHandle>, i32>>>>>,
            pub m_RemoveList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
        }
        methods {
            inst fn AddResourceToPool(texDesc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, resource: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, currentFrameIndex: i32) -> bool;
            inst fn Cleanup();
            static fn CreateTextureDesc(desc: crate::UnityEngine::RenderTextureDescriptor, textureSizeMode: crate::UnityEngine::Rendering::RenderGraphModule::TextureSizeMode, anisoLevel: i32, mipMapBias: f32, filterMode: crate::UnityEngine::FilterMode, wrapMode: crate::UnityEngine::TextureWrapMode, name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc;
            inst fn GetHashCodeWithNameHash(texDesc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>) -> i32;
            inst fn LogDebugInfo();
            ctor fn New();
            inst fn PurgeUnusedResources(currentFrameIndex: i32);
            static fn ShouldReleaseResource(lastUsedFrameIndex: i32, currentFrameIndex: i32) -> bool;
            inst fn TryGetResource(texDesc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, resource: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>, usepool: bool) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_staleResourceCapacity() -> i32;
            inst fn set_staleResourceCapacity(value: i32);
        }
    }
}
