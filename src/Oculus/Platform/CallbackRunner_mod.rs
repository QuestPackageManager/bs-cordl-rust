use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+CallbackRunner")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "CallbackRunner", feature = "Oculus+Platform+CallbackRunner")]
    class CallbackRunner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub IsPersistantBetweenSceneLoads: bool,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnApplicationQuit();
            inst fn OnDestroy();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            static fn ovr_UnityResetTestPlatform();
        }
    }
}
