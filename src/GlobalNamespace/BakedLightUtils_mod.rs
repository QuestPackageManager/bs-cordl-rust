use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BakedLightUtils")]
cordl_type! {
    #[il2cpp("", "BakedLightUtils", feature = "BakedLightUtils")]
    class BakedLightUtils: __il::Il2CppObject {
        consts {
            kDepthOnlyShaderName: &'static str = "Custom/SetDepthOnly";
            kMirrorParentNameToIgnore: &'static str = "PlayersPlace";
        }
        methods {
            static fn ValidateBakedLights(activeSceneRootObject: __il::Gc<crate::UnityEngine::GameObject>, envScene: crate::UnityEngine::SceneManagement::Scene, validateBakedGIEnabled: bool);
            static fn ValidateLoadedEnvironmentScene(validateBakedGIEnabled: bool, optionalEnvScene: crate::System::Nullable_1<crate::UnityEngine::SceneManagement::Scene>);
            static fn ValidateMirrors(activeSceneRootObject: __il::Gc<crate::UnityEngine::GameObject>, envScene: crate::UnityEngine::SceneManagement::Scene);
        }
    }
}
