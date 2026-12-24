use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSceneModelLoader")]
cordl_type! {
    #[il2cpp("", "OVRSceneModelLoader", feature = "OVRSceneModelLoader")]
    class OVRSceneModelLoader: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _SceneManager_k__BackingField: __il::Gc<crate::GlobalNamespace::OVRSceneManager>,
            pub _sceneCaptureRequested: bool,
        }
        consts {
            RetryingReminderDelay: f32 = 10f32;
        }
        methods {
            inst fn AttemptToLoadSceneModel() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn LoadSceneModel();
            ctor fn New();
            virtual(6) fn OnLoadSceneModelFailedPermissionNotGranted();
            virtual(9) fn OnNewSceneModelAvailable();
            virtual(8) fn OnNoSceneModelToLoad();
            virtual(10) fn OnSceneCaptureReturnedWithoutError();
            virtual(7) fn OnSceneModelLoadedSuccessfully();
            virtual(5) fn OnStart();
            virtual(11) fn OnUnexpectedErrorWithSceneCapture();
            static fn RequestScenePermissionAsync() -> crate::GlobalNamespace::OVRTask_1<bool>;
            virtual(4) fn Start();
            static fn _RequestScenePermissionAsync_g__RequestPermissionOnAndroid_9_0() -> crate::GlobalNamespace::OVRTask_1<bool> = "<RequestScenePermissionAsync>g__RequestPermissionOnAndroid|9_0";
            inst fn _ctor() = ".ctor";
            inst fn get_SceneManager() -> __il::Gc<crate::GlobalNamespace::OVRSceneManager>;
            inst fn set_SceneManager(value: __il::Gc<crate::GlobalNamespace::OVRSceneManager>);
        }
    }
}
