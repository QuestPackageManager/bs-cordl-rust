use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteCutInfo")]
cordl_type! {
    #[il2cpp("", "NoteCutInfo", feature = "NoteCutInfo")]
    struct NoteCutInfo {
        fields {
            pub noteData: __il::Gc<crate::GlobalNamespace::NoteData>,
            pub speedOK: bool,
            pub directionOK: bool,
            pub saberTypeOK: bool,
            pub wasCutTooSoon: bool,
            pub saberSpeed: f32,
            pub saberDir: crate::UnityEngine::Vector3,
            pub saberType: crate::GlobalNamespace::SaberType,
            pub timeDeviation: f32,
            pub cutDirDeviation: f32,
            pub cutPoint: crate::UnityEngine::Vector3,
            pub cutNormal: crate::UnityEngine::Vector3,
            pub cutAngle: f32,
            pub cutDistanceToCenter: f32,
            pub worldRotation: crate::UnityEngine::Quaternion,
            pub inverseWorldRotation: crate::UnityEngine::Quaternion,
            pub noteRotation: crate::UnityEngine::Quaternion,
            pub notePosition: crate::UnityEngine::Vector3,
            pub saberMovementData: __il::Gc<crate::GlobalNamespace::ISaberMovementData>,
        }
        types {
            #[cfg(feature = "NoteCutInfo+FailReason")]
            pub FailReason = crate::GlobalNamespace::NoteCutInfo_FailReason;
        }
        methods {
            inst fn _ctor(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, speedOK: bool, directionOK: bool, saberTypeOK: bool, wasCutTooSoon: bool, saberSpeed: f32, saberDir: crate::UnityEngine::Vector3, saberType: crate::GlobalNamespace::SaberType, timeDeviation: f32, cutDirDeviation: f32, cutPoint: crate::UnityEngine::Vector3, cutNormal: crate::UnityEngine::Vector3, cutDistanceToCenter: f32, cutAngle: f32, worldRotation: crate::UnityEngine::Quaternion, inverseWorldRotation: crate::UnityEngine::Quaternion, noteRotation: crate::UnityEngine::Quaternion, notePosition: crate::UnityEngine::Vector3, saberMovementData: __il::Gc<crate::GlobalNamespace::ISaberMovementData>) = ".ctor";
            inst fn get_allExceptSaberTypeIsOK() -> bool;
            inst fn get_allIsOK() -> bool;
            inst fn get_failReason() -> crate::GlobalNamespace::NoteCutInfo_FailReason;
        }
    }
}
#[cfg(feature = "cordl_class_NoteCutInfo+FailReason")]
cordl_type! {
    #[il2cpp("", "NoteCutInfo/FailReason")]
    enum NoteCutInfo_FailReason: i32 {
        CutHarder = 3i32,
        None = 0i32,
        TooSoon = 1i32,
        WrongColor = 2i32,
        WrongDirection = 4i32,
    }
}
