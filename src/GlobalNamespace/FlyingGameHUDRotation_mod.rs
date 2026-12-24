use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FlyingGameHUDRotation")]
cordl_type! {
    #[il2cpp("", "FlyingGameHUDRotation", feature = "FlyingGameHUDRotation")]
    class FlyingGameHUDRotation: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _smooth: f32,
            pub _beatLineManager: __il::Gc<crate::GlobalNamespace::BeatLineManager>,
            pub _environmentSpawnRotation: __il::Gc<crate::GlobalNamespace::EnvironmentSpawnRotation>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _prevYAngle: f32,
            pub _yAngle: f32,
        }
        methods {
            inst fn FixedUpdate();
            inst fn LateUpdate();
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
