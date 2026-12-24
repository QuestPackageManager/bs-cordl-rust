use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerOffsetPositionByLocalPlayerPosition")]
cordl_type! {
    #[il2cpp("", "MultiplayerOffsetPositionByLocalPlayerPosition", feature = "MultiplayerOffsetPositionByLocalPlayerPosition")]
    class MultiplayerOffsetPositionByLocalPlayerPosition: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _multiplayerPlayersManager: __il::Gc<crate::GlobalNamespace::MultiplayerPlayersManager>,
            pub _positionOffset: crate::UnityEngine::Vector3,
            pub _rotationOffset: crate::UnityEngine::Quaternion,
            pub _lastParentPosition: crate::UnityEngine::Vector3,
            pub _lastParentRotation: crate::UnityEngine::Quaternion,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn SetEnabled(isEnabled: bool);
            inst fn Update();
            inst fn UpdatePositionAndRotationIfNeeded();
            inst fn _ctor() = ".ctor";
        }
    }
}
