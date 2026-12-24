use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRRenderingParamsSetup")]
cordl_type! {
    #[il2cpp("", "VRRenderingParamsSetup", feature = "VRRenderingParamsSetup")]
    class VRRenderingParamsSetup: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _sceneType: crate::GlobalNamespace::SceneType,
            pub _applicator: __il::Gc<crate::GlobalNamespace::IRenderingParamsApplicator>,
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
        }
        methods {
            ctor fn New();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
