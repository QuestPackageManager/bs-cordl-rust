use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+SingleHistoryBase")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "SingleHistoryBase", feature = "UnityEngine+Rendering+Universal+SingleHistoryBase")]
    class SingleHistoryBase: crate::UnityEngine::Rendering::CameraHistoryItem, fields_at = 0x1c, contract = SingleHistoryBase_Methods {
        fields {
            pub m_Id: i32,
            pub m_Descriptor: crate::UnityEngine::RenderTextureDescriptor,
            pub m_DescKey: crate::UnityEngine::Hash128,
        }
        methods {
            inst fn Alloc(desc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>);
            inst fn GetCurrentTexture() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            abstract(8) fn GetHistoryDescriptor(cameraDesc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>) -> crate::UnityEngine::RenderTextureDescriptor;
            abstract(6) fn GetHistoryFrameCount() -> i32;
            abstract(7) fn GetHistoryName() -> __il::Gc<__il::Il2CppString>;
            inst fn GetPreviousTexture() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn GetTexture(frameIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn IsAllocated() -> bool;
            inst fn IsDirty(desc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>) -> bool;
            ctor fn New();
            virtual(5) fn OnCreate(owner: __il::Gc<crate::UnityEngine::Rendering::BufferedRTHandleSystem>, typeId: u32);
            virtual(4) fn Reset();
            inst fn Update(cameraDesc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
