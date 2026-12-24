use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CameraHistoryItem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CameraHistoryItem", feature = "UnityEngine+Rendering+CameraHistoryItem")]
    class CameraHistoryItem: crate::UnityEngine::Rendering::ContextItem, contract = CameraHistoryItem_Methods {
        fields {
            pub m_owner: __il::Gc<crate::UnityEngine::Rendering::BufferedRTHandleSystem>,
            pub m_TypeId: u32,
        }
        methods {
            inst fn AllocHistoryFrameRT_FilterMode_Il2CppString1(id: i32, count: i32, desc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, filterMode: crate::UnityEngine::FilterMode, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle> = "AllocHistoryFrameRT";
            inst fn AllocHistoryFrameRT_Il2CppString0(id: i32, count: i32, desc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle> = "AllocHistoryFrameRT";
            inst fn GetCurrentFrameRT(id: i32) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn GetPreviousFrameRT(id: i32) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn MakeId(index: u32) -> i32;
            ctor fn New();
            virtual(5) fn OnCreate(owner: __il::Gc<crate::UnityEngine::Rendering::BufferedRTHandleSystem>, typeId: u32);
            inst fn ReleaseHistoryFrameRT(id: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_storage() -> __il::Gc<crate::UnityEngine::Rendering::BufferedRTHandleSystem>;
        }
    }
}
