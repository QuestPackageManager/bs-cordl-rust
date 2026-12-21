use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+StpHistory")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "StpHistory", feature = "UnityEngine+Rendering+Universal+StpHistory")]
    class StpHistory: crate::UnityEngine::Rendering::CameraHistoryItem {
        fields {
            pub m_historyContexts: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::STP_HistoryContext>>>,
        }
        methods {
            inst fn GetHistoryContext(eyeIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::STP_HistoryContext>;
            ctor fn New();
            virtual(5) fn OnCreate(owner: __il::Gc<crate::UnityEngine::Rendering::BufferedRTHandleSystem>, typeId: u32);
            virtual(4) fn Reset();
            inst fn Update(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
