use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalAdditionalCameraData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalAdditionalCameraData", feature = "UnityEngine+Rendering+Universal+UniversalAdditionalCameraData")]
    class UniversalAdditionalCameraData: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
            crate::UnityEngine::Rendering::IAdditionalData,
        }
        fields {
            pub m_RenderShadows: bool,
            pub m_RequiresDepthTextureOption: crate::UnityEngine::Rendering::Universal::CameraOverrideOption,
            pub m_RequiresOpaqueTextureOption: crate::UnityEngine::Rendering::Universal::CameraOverrideOption,
            pub m_CameraType: crate::UnityEngine::Rendering::Universal::CameraRenderType,
            pub m_Cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>,
            pub m_RendererIndex: i32,
            pub m_VolumeLayerMask: crate::UnityEngine::LayerMask,
            pub m_VolumeTrigger: __il::Gc<crate::UnityEngine::Transform>,
            pub m_VolumeFrameworkUpdateModeOption: crate::UnityEngine::Rendering::Universal::VolumeFrameworkUpdateMode,
            pub m_RenderPostProcessing: bool,
            pub m_Antialiasing: crate::UnityEngine::Rendering::Universal::AntialiasingMode,
            pub m_AntialiasingQuality: crate::UnityEngine::Rendering::Universal::AntialiasingQuality,
            pub m_StopNaN: bool,
            pub m_Dithering: bool,
            pub m_ClearDepth: bool,
            pub m_AllowXRRendering: bool,
            pub m_AllowHDROutput: bool,
            pub m_UseScreenCoordOverride: bool,
            pub m_ScreenSizeOverride: crate::UnityEngine::Vector4,
            pub m_ScreenCoordScaleBias: crate::UnityEngine::Vector4,
            pub m_Camera: __il::Gc<crate::UnityEngine::Camera>,
            pub m_RequiresDepthTexture: bool,
            pub m_RequiresColorTexture: bool,
            pub m_MotionVectorsPersistentData: __il::Gc<crate::UnityEngine::Rendering::Universal::MotionVectorsPersistentData>,
            pub m_History: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraHistory>,
            pub m_TaaSettings: crate::UnityEngine::Rendering::Universal::TemporalAA_Settings,
            pub m_VolumeStack: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>,
            pub m_Version: crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData_Version,
        }
        consts {
            k_BaseCameraGizmoPath: &'static str = "Packages/com.unity.render-pipelines.universal/Editor/Gizmos/Camera_Base.png";
            k_GizmoPath: &'static str = "Packages/com.unity.render-pipelines.universal/Editor/Gizmos/";
            k_OverlayCameraGizmoPath: &'static str = "Packages/com.unity.render-pipelines.universal/Editor/Gizmos/Camera_Base.png";
            k_PostProcessingGizmoPath: &'static str = "Packages/com.unity.render-pipelines.universal/Editor/Gizmos/Camera_PostProcessing.png";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalAdditionalCameraData+Version")]
            pub Version = crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData_Version;
        }
        methods {
            inst fn GetOrCreateVolumeStack();
            inst fn GetRawRenderer() -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>;
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDrawGizmos();
            inst fn OnValidate();
            inst fn SetRenderer(index: i32);
            inst fn Start();
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn UpdateCameraStack();
            inst fn _ctor() = ".ctor";
            inst fn get_allowHDROutput() -> bool;
            inst fn get_allowXRRendering() -> bool;
            inst fn get_antialiasing() -> crate::UnityEngine::Rendering::Universal::AntialiasingMode;
            inst fn get_antialiasingQuality() -> crate::UnityEngine::Rendering::Universal::AntialiasingQuality;
            inst fn get_camera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_cameraStack() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>;
            inst fn get_clearDepth() -> bool;
            static fn get_defaultAdditionalCameraData() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalCameraData>;
            inst fn get_dithering() -> bool;
            inst fn get_history() -> __il::Gc<crate::UnityEngine::Rendering::ICameraHistoryReadAccess>;
            inst fn get_historyManager() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraHistory>;
            inst fn get_motionVectorsPersistentData() -> __il::Gc<crate::UnityEngine::Rendering::Universal::MotionVectorsPersistentData>;
            inst fn get_renderPostProcessing() -> bool;
            inst fn get_renderShadows() -> bool;
            inst fn get_renderType() -> crate::UnityEngine::Rendering::Universal::CameraRenderType;
            inst fn get_requiresColorOption() -> crate::UnityEngine::Rendering::Universal::CameraOverrideOption;
            inst fn get_requiresColorTexture() -> bool;
            inst fn get_requiresDepthOption() -> crate::UnityEngine::Rendering::Universal::CameraOverrideOption;
            inst fn get_requiresDepthTexture() -> bool;
            inst fn get_requiresVolumeFrameworkUpdate() -> bool;
            inst fn get_resetHistory() -> bool;
            inst fn get_screenCoordScaleBias() -> crate::UnityEngine::Vector4;
            inst fn get_screenSizeOverride() -> crate::UnityEngine::Vector4;
            inst fn get_scriptableRenderer() -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>;
            inst fn get_stopNaN() -> bool;
            inst fn get_taaSettings() -> crate::UnityEngine::Rendering::Universal::TemporalAA_Settings as __il::ByRefMut<crate::UnityEngine::Rendering::Universal::TemporalAA_Settings>;
            inst fn get_useScreenCoordOverride() -> bool;
            inst fn get_version() -> f32;
            inst fn get_volumeFrameworkUpdateMode() -> crate::UnityEngine::Rendering::Universal::VolumeFrameworkUpdateMode;
            inst fn get_volumeLayerMask() -> crate::UnityEngine::LayerMask;
            inst fn get_volumeStack() -> __il::Gc<crate::UnityEngine::Rendering::VolumeStack>;
            inst fn get_volumeTrigger() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn set_allowHDROutput(value: bool);
            inst fn set_allowXRRendering(value: bool);
            inst fn set_antialiasing(value: crate::UnityEngine::Rendering::Universal::AntialiasingMode);
            inst fn set_antialiasingQuality(value: crate::UnityEngine::Rendering::Universal::AntialiasingQuality);
            inst fn set_dithering(value: bool);
            inst fn set_renderPostProcessing(value: bool);
            inst fn set_renderShadows(value: bool);
            inst fn set_renderType(value: crate::UnityEngine::Rendering::Universal::CameraRenderType);
            inst fn set_requiresColorOption(value: crate::UnityEngine::Rendering::Universal::CameraOverrideOption);
            inst fn set_requiresColorTexture(value: bool);
            inst fn set_requiresDepthOption(value: crate::UnityEngine::Rendering::Universal::CameraOverrideOption);
            inst fn set_requiresDepthTexture(value: bool);
            inst fn set_resetHistory(value: bool);
            inst fn set_screenCoordScaleBias(value: crate::UnityEngine::Vector4);
            inst fn set_screenSizeOverride(value: crate::UnityEngine::Vector4);
            inst fn set_stopNaN(value: bool);
            inst fn set_useScreenCoordOverride(value: bool);
            inst fn set_volumeFrameworkUpdateMode(value: crate::UnityEngine::Rendering::Universal::VolumeFrameworkUpdateMode);
            inst fn set_volumeLayerMask(value: crate::UnityEngine::LayerMask);
            inst fn set_volumeStack(value: __il::Gc<crate::UnityEngine::Rendering::VolumeStack>);
            inst fn set_volumeTrigger(value: __il::Gc<crate::UnityEngine::Transform>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalAdditionalCameraData+Version"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalAdditionalCameraData/Version")]
    enum UniversalAdditionalCameraData_Version: i32 {
        Count = 3i32,
        DepthAndOpaqueTextureOptions = 2i32,
        Initial = 0i32,
    }
}
