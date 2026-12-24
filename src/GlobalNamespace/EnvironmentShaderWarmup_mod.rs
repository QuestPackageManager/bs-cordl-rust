use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentShaderWarmup")]
cordl_type! {
    #[il2cpp("", "EnvironmentShaderWarmup", feature = "EnvironmentShaderWarmup")]
    class EnvironmentShaderWarmup: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _materials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
            pub _mainCamera: __il::Gc<crate::GlobalNamespace::MainCamera>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _parentingTransform: __il::Gc<crate::UnityEngine::Transform>,
        }
        consts {
            kNumberOfColumns: i32 = 4i32;
            kNumberOfRows: i32 = 4i32;
        }
        methods {
            ctor fn New();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
