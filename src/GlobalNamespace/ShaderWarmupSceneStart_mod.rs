use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ShaderWarmupSceneStart")]
cordl_type! {
    #[il2cpp("", "ShaderWarmupSceneStart", feature = "ShaderWarmupSceneStart")]
    class ShaderWarmupSceneStart: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::ShaderWarmupSceneSetupData>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
        }
        methods {
            ctor fn New();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
