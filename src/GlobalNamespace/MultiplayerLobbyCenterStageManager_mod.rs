use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLobbyCenterStageManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyCenterStageManager", feature = "MultiplayerLobbyCenterStageManager")]
    class MultiplayerLobbyCenterStageManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _centerObjectTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _centerStageScreenController: __il::Gc<crate::GlobalNamespace::CenterStageScreenController>,
            pub _lobbyStateDataModel: __il::Gc<crate::GlobalNamespace::ILobbyStateDataModel>,
            pub _innerCircleRadius: f32,
            pub _minOuterCircleRadius: f32,
        }
        methods {
            inst fn ActivateCenterStageManager();
            inst fn DeactivateCenterStageManager();
            inst fn Init(innerCircleRadius: f32, minOuterCircleRadius: f32);
            ctor fn New();
            inst fn RecalculateCenterPosition();
            inst fn _ctor() = ".ctor";
        }
    }
}
