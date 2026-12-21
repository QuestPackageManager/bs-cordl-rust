use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteCutDirectionExtensions")]
cordl_type! {
    #[il2cpp("", "NoteCutDirectionExtensions", feature = "NoteCutDirectionExtensions")]
    class NoteCutDirectionExtensions: __il::Il2CppObject {
        methods {
            static fn Direction(cutDirection: crate::GlobalNamespace::NoteCutDirection) -> crate::UnityEngine::Vector2;
            static fn DirectionSign(cutDirection: crate::GlobalNamespace::NoteCutDirection) -> crate::UnityEngine::Vector2Int;
            static fn IsMainDirection(cutDirection: crate::GlobalNamespace::NoteCutDirection) -> bool;
            static fn IsOnSamePlane(noteCutDirection1: crate::GlobalNamespace::NoteCutDirection, noteCutDirection2: crate::GlobalNamespace::NoteCutDirection) -> bool;
            static fn MainNoteCutDirectionFromCutDirAngle(angle: f32) -> crate::GlobalNamespace::NoteCutDirection;
            static fn Mirrored(cutDirection: crate::GlobalNamespace::NoteCutDirection) -> crate::GlobalNamespace::NoteCutDirection;
            static fn NoteCutDirectionFromDirection(direction: crate::UnityEngine::Vector3) -> crate::GlobalNamespace::NoteCutDirection;
            static fn Opposite(cutDirection: crate::GlobalNamespace::NoteCutDirection) -> crate::GlobalNamespace::NoteCutDirection;
            static fn Rotation(cutDirection: crate::GlobalNamespace::NoteCutDirection, offset: f32) -> crate::UnityEngine::Quaternion;
            static fn RotationAngle(cutDirection: crate::GlobalNamespace::NoteCutDirection) -> f32;
        }
    }
}
