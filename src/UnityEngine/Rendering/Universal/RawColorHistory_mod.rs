use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RawColorHistory")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RawColorHistory", feature = "UnityEngine+Rendering+Universal+RawColorHistory")]
    class RawColorHistory: crate::UnityEngine::Rendering::CameraHistoryItem {
        fields {
            pub m_Ids: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_Descriptor: crate::UnityEngine::RenderTextureDescriptor,
            pub m_DescKey: crate::UnityEngine::Hash128,
        }
        methods {
            inst fn Alloc(desc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, xrMultipassEnabled: bool);
            inst fn GetCurrentTexture(eyeIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn GetHistoryDescriptor(cameraDesc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>) -> crate::UnityEngine::RenderTextureDescriptor;
            inst fn GetPreviousTexture(eyeIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn IsAllocated() -> bool;
            inst fn IsDirty(desc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>) -> bool;
            ctor fn New();
            virtual(5) fn OnCreate(owner: __il::Gc<crate::UnityEngine::Rendering::BufferedRTHandleSystem>, typeId: u32);
            virtual(4) fn Reset();
            inst fn Update(cameraDesc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, xrMultipassEnabled: bool) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
