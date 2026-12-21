use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+LIV")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "LIV", feature = "LIV+SDK+Unity+LIV")]
    class LIV: crate::UnityEngine::MonoBehaviour {
        fields {
            pub onActivate: __il::Gc<crate::System::Action>,
            pub onPreRender: __il::Gc<crate::System::Action_1<__il::Gc<crate::LIV::SDK::Unity::SDKRender>>>,
            pub onPreRenderBackground: __il::Gc<crate::System::Action_1<__il::Gc<crate::LIV::SDK::Unity::SDKRender>>>,
            pub onPostRenderBackground: __il::Gc<crate::System::Action_1<__il::Gc<crate::LIV::SDK::Unity::SDKRender>>>,
            pub onPreRenderForeground: __il::Gc<crate::System::Action_1<__il::Gc<crate::LIV::SDK::Unity::SDKRender>>>,
            pub onPostRenderForeground: __il::Gc<crate::System::Action_1<__il::Gc<crate::LIV::SDK::Unity::SDKRender>>>,
            pub onPostRender: __il::Gc<crate::System::Action_1<__il::Gc<crate::LIV::SDK::Unity::SDKRender>>>,
            pub onDeactivate: __il::Gc<crate::System::Action>,
            pub _stage: __il::Gc<crate::UnityEngine::Transform>,
            pub _stageTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _HMDCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub _MRCameraPrefab: __il::Gc<crate::UnityEngine::Camera>,
            pub _disableStandardAssets: bool,
            pub _spectatorLayerMask: crate::UnityEngine::LayerMask,
            pub _excludeBehaviours: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _fixPostEffectsAlpha: bool,
            pub _isActive: bool,
            pub _render: __il::Gc<crate::LIV::SDK::Unity::SDKRender>,
            pub _wasReady: bool,
            pub _invalidate: crate::LIV::SDK::Unity::INVALIDATION_FLAGS,
            pub _stageCandidate: __il::Gc<crate::UnityEngine::Transform>,
            pub _HMDCameraCandidate: __il::Gc<crate::UnityEngine::Camera>,
            pub _MRCameraPrefabCandidate: __il::Gc<crate::UnityEngine::Camera>,
            pub _excludeBehavioursCandidate: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _enabled: bool,
            pub _waitForEndOfFrameCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
        }
        methods {
            inst fn Activate();
            inst fn CreateAssets();
            inst fn DestroyAssets();
            inst fn Invalidate();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnSDKActivate();
            inst fn OnSDKDeactivate();
            inst fn OnSDKReadyChanged(value: bool);
            inst fn StartRenderCoroutine();
            inst fn StopRenderCoroutine();
            inst fn SubmitSDKOutput();
            inst fn Update();
            inst fn UpdateSDKReady();
            inst fn WaitForUnityEndOfFrame() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
            inst fn get_HMDCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_MRCameraPrefab() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get__isReady() -> bool;
            inst fn get_disableStandardAssets() -> bool;
            inst fn get_excludeBehaviours() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_fixPostEffectsAlpha() -> bool;
            inst fn get_isActive() -> bool;
            inst fn get_isValid() -> bool;
            inst fn get_render() -> __il::Gc<crate::LIV::SDK::Unity::SDKRender>;
            inst fn get_spectatorLayerMask() -> crate::UnityEngine::LayerMask;
            inst fn get_stage() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_stageLocalToWorldMatrix() -> crate::UnityEngine::Matrix4x4;
            inst fn get_stageTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_stageWorldToLocalMatrix() -> crate::UnityEngine::Matrix4x4;
            inst fn get_trackedSpaceOrigin() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn set_HMDCamera(value: __il::Gc<crate::UnityEngine::Camera>);
            inst fn set_MRCameraPrefab(value: __il::Gc<crate::UnityEngine::Camera>);
            inst fn set_disableStandardAssets(value: bool);
            inst fn set_excludeBehaviours(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn set_fixPostEffectsAlpha(value: bool);
            inst fn set_spectatorLayerMask(value: crate::UnityEngine::LayerMask);
            inst fn set_stage(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_stageTransform(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_trackedSpaceOrigin(value: __il::Gc<crate::UnityEngine::Transform>);
        }
    }
}
