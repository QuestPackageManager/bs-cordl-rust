use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObstacleShaderWarmup")]
cordl_type! {
    #[il2cpp("", "ObstacleShaderWarmup", feature = "ObstacleShaderWarmup")]
    class ObstacleShaderWarmup: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _obstacleMaterialSetter: __il::Gc<crate::GlobalNamespace::ObstacleMaterialSetter>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
