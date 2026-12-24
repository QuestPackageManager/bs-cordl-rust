use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSceneLoader")]
cordl_type! {
    #[il2cpp("", "OVRSceneLoader", feature = "OVRSceneLoader")]
    class OVRSceneLoader: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub sceneCheckIntervalSeconds: f32,
            pub logCloseTime: f32,
            pub mainCanvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub logTextBox: __il::Gc<crate::UnityEngine::UI::Text>,
            pub loadSceneOperation: __il::Gc<crate::UnityEngine::AsyncOperation>,
            pub formattedLogText: __il::Gc<__il::Il2CppString>,
            pub closeLogTimer: f32,
            pub closeLogDialogue: bool,
            pub canvasPosUpdated: bool,
            pub scenePath: __il::Gc<__il::Il2CppString>,
            pub sceneLoadDataPath: __il::Gc<__il::Il2CppString>,
            pub loadedAssetBundles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AssetBundle>>>,
            pub currentSceneInfo: crate::GlobalNamespace::OVRSceneLoader_SceneInfo,
        }
        consts {
            externalStoragePath: &'static str = "/sdcard/Android/data";
            resourceBundleName: &'static str = "asset_resources";
            sceneLoadDataName: &'static str = "SceneLoadData.txt";
        }
        types {
            #[cfg(feature = "OVRSceneLoader+SceneInfo")]
            pub SceneInfo = crate::GlobalNamespace::OVRSceneLoader_SceneInfo;
        }
        methods {
            inst fn Awake();
            inst fn DelayCanvasPosUpdate() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn DestroyAllGameObjects();
            inst fn GetSceneInfo() -> crate::GlobalNamespace::OVRSceneLoader_SceneInfo;
            inst fn LoadScene(sceneInfo: crate::GlobalNamespace::OVRSceneLoader_SceneInfo);
            inst fn LoadSceneOperation_completed(obj: __il::Gc<crate::UnityEngine::AsyncOperation>);
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn UpdateCanvasPosition();
            inst fn _ctor() = ".ctor";
            inst fn onCheckSceneCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRSceneLoader+SceneInfo")]
cordl_type! {
    #[il2cpp("", "OVRSceneLoader/SceneInfo", feature = "OVRSceneLoader+SceneInfo")]
    struct OVRSceneLoader_SceneInfo {
        fields {
            pub scenes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub version: i64,
        }
        methods {
            inst fn _ctor(sceneList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, currentSceneEpochVersion: i64) = ".ctor";
        }
    }
}
