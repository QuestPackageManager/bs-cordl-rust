use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+TaaHistory")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "TaaHistory", feature = "UnityEngine+Rendering+Universal+TaaHistory")]
    class TaaHistory: crate::UnityEngine::Rendering::CameraHistoryItem {
        fields {
            pub m_TaaAccumulationTextureIds: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_TaaAccumulationVersions: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_Descriptor: crate::UnityEngine::RenderTextureDescriptor,
            pub m_DescKey: crate::UnityEngine::Hash128,
        }
        methods {
            inst fn Alloc(desc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, xrMultipassEnabled: bool);
            inst fn GetAccumulationTexture(eyeIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn GetAccumulationVersion(eyeIndex: i32) -> i32;
            inst fn IsDirty(desc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>) -> bool;
            inst fn IsValid() -> bool;
            ctor fn New();
            virtual(5) fn OnCreate(owner: __il::Gc<crate::UnityEngine::Rendering::BufferedRTHandleSystem>, typeId: u32);
            virtual(4) fn Reset();
            inst fn SetAccumulationVersion(eyeIndex: i32, version: i32);
            inst fn Update(cameraDesc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, xrMultipassEnabled: bool) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
