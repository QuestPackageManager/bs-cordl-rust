use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRExternalComposition")]
cordl_type! {
    #[il2cpp("", "OVRExternalComposition", feature = "OVRExternalComposition")]
    class OVRExternalComposition: crate::GlobalNamespace::OVRComposition {
        fields {
            pub previousMainCameraObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub foregroundCameraGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub foregroundCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub backgroundCameraGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub backgroundCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub skipFrame: bool,
            pub fpsThreshold: f32,
            pub isFrameSkipped: bool,
            pub renderCombinedFrame: bool,
            pub audioListener: __il::Gc<crate::UnityEngine::AudioListener>,
            pub audioFilter: __il::Gc<crate::GlobalNamespace::OVRMRAudioFilter>,
            pub mrcRenderTextureArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub frameIndex: i32,
            pub lastMrcEncodeFrameSyncId: i32,
            pub mrcForegroundRenderTextureArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub cameraPoseTimeArray: __il::Gc<__il::Il2CppArray<f64>>,
            pub cachedAudioDataArray: __il::Gc<__il::Il2CppArray<f32>>,
            pub audioDataLock: __il::Gc<__il::Il2CppObject>,
            pub cachedAudioData: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub cachedChannels: i32,
        }
        methods {
            inst fn CacheAudioData(data: __il::Gc<__il::Il2CppArray<f32>>, channels: i32);
            inst fn CastMrcFrame(castTextureIndex: i32) -> i32;
            virtual(6) fn Cleanup();
            inst fn CleanupAudioFilter();
            virtual(4) fn CompositionMethod() -> crate::GlobalNamespace::OVRManager_CompositionMethod;
            inst fn DisplayRefreshRateChanged(fromRefreshRate: f32, toRefreshRate: f32);
            inst fn GetAndResetAudioData(audioData: __il::ByRefMut<__il::Gc<__il::Il2CppArray<f32>>>, audioFrames: __il::ByRefMut<i32>, channels: __il::ByRefMut<i32>);
            ctor fn New(parentObject: __il::Gc<crate::UnityEngine::GameObject>, mainCamera: __il::Gc<crate::UnityEngine::Camera>, configuration: __il::Gc<crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration>);
            inst fn RefreshAudioFilter(mainCamera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn RefreshCameraObjects(parentObject: __il::Gc<crate::UnityEngine::GameObject>, mainCamera: __il::Gc<crate::UnityEngine::Camera>, configuration: __il::Gc<crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration>);
            inst fn SetCameraTargetTexture(drawTextureIndex: i32);
            virtual(5) fn Update(gameObject: __il::Gc<crate::UnityEngine::GameObject>, mainCamera: __il::Gc<crate::UnityEngine::Camera>, configuration: __il::Gc<crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration>, trackingOrigin: crate::GlobalNamespace::OVRManager_TrackingOrigin);
            inst fn _ctor(parentObject: __il::Gc<crate::UnityEngine::GameObject>, mainCamera: __il::Gc<crate::UnityEngine::Camera>, configuration: __il::Gc<crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration>) = ".ctor";
        }
    }
}
