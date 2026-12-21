use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+MotionVectorsPersistentData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "MotionVectorsPersistentData", feature = "UnityEngine+Rendering+Universal+MotionVectorsPersistentData")]
    class MotionVectorsPersistentData: __il::Il2CppObject {
        fields {
            pub m_stagingMatrixArray: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_numPreviousViews: i32,
            pub m_Projection: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_View: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_ViewProjection: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_PreviousProjection: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_PreviousView: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_PreviousViewProjection: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_PreviousPreviousProjection: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_PreviousPreviousView: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_LastFrameIndex: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_PrevAspectRatio: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_deltaTime: f32,
            pub m_lastDeltaTime: f32,
            pub m_worldSpaceCameraPos: crate::UnityEngine::Vector3,
            pub m_previousWorldSpaceCameraPos: crate::UnityEngine::Vector3,
            pub m_previousPreviousWorldSpaceCameraPos: crate::UnityEngine::Vector3,
        }
        consts {
            k_EyeCount: i32 = 4i32;
            k_MaxViewPerPass: i32 = 2i32;
        }
        methods {
            static fn GetXRMultiPassId(xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>) -> i32;
            ctor fn New();
            inst fn Reset();
            inst fn SetGlobalMotionMatrices(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>);
            inst fn Update(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            inst fn _ctor() = ".ctor";
            inst fn get_deltaTime() -> f32;
            inst fn get_lastDeltaTime() -> f32;
            inst fn get_lastFrameIndex() -> i32;
            inst fn get_previousPreviousProjectionStereo() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn get_previousPreviousViewStereo() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn get_previousPreviousWorldSpaceCameraPos() -> crate::UnityEngine::Vector3;
            inst fn get_previousProjectionStereo() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn get_previousViewProjection() -> crate::UnityEngine::Matrix4x4;
            inst fn get_previousViewProjectionStereo() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn get_previousViewStereo() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn get_previousWorldSpaceCameraPos() -> crate::UnityEngine::Vector3;
            inst fn get_projectionStereo() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn get_stagingMatrixStereo() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn get_viewProjection() -> crate::UnityEngine::Matrix4x4;
            inst fn get_viewProjectionStereo() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn get_viewStereo() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn get_worldSpaceCameraPos() -> crate::UnityEngine::Vector3;
        }
    }
}
