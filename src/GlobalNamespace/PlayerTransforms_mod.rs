use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerTransforms")]
cordl_type! {
    #[il2cpp("", "PlayerTransforms", feature = "PlayerTransforms")]
    class PlayerTransforms: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _headTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _originTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftHandTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightHandTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _beatmapKey: crate::System::Nullable_1<crate::GlobalNamespace::BeatmapKey>,
            pub _overrideHeadPos: bool,
            pub _headWorldPos: crate::UnityEngine::Vector3,
            pub _headWorldRot: crate::UnityEngine::Quaternion,
            pub _headPseudoLocalPos: crate::UnityEngine::Vector3,
            pub _headPseudoLocalRot: crate::UnityEngine::Quaternion,
            pub _headPseudoLocalZOnlyPos: crate::UnityEngine::Vector3,
            pub _rawHeadPseudoLocalPos: crate::UnityEngine::Vector3,
            pub _rawHeadPseudoLocalRot: crate::UnityEngine::Quaternion,
            pub _leftHandPseudoLocalPos: crate::UnityEngine::Vector3,
            pub _leftHandPseudoLocalRot: crate::UnityEngine::Quaternion,
            pub _rightHandPseudoLocalPos: crate::UnityEngine::Vector3,
            pub _rightHandPseudoLocalRot: crate::UnityEngine::Quaternion,
            pub _originParentTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _useOriginParentTransformForPseudoLocalCalculations: bool,
        }
        methods {
            inst fn Awake();
            inst fn ClearHeadPositionOverride();
            ctor fn New();
            inst fn OverrideHeadPos(pos: crate::UnityEngine::Vector3);
            inst fn Update();
            inst fn UpdateHands();
            inst fn UpdateHead();
            inst fn _ctor() = ".ctor";
            inst fn get_headPseudoLocalPos() -> crate::UnityEngine::Vector3;
            inst fn get_headPseudoLocalRot() -> crate::UnityEngine::Quaternion;
            inst fn get_headPseudoLocalZOnlyPos() -> crate::UnityEngine::Vector3;
            inst fn get_headWorldPos() -> crate::UnityEngine::Vector3;
            inst fn get_headWorldRot() -> crate::UnityEngine::Quaternion;
            inst fn get_leftHandPseudoLocalPos() -> crate::UnityEngine::Vector3;
            inst fn get_leftHandPseudoLocalRot() -> crate::UnityEngine::Quaternion;
            inst fn get_rawHeadPseudoLocalPos() -> crate::UnityEngine::Vector3;
            inst fn get_rawHeadPseudoLocalRot() -> crate::UnityEngine::Quaternion;
            inst fn get_rightHandPseudoLocalPos() -> crate::UnityEngine::Vector3;
            inst fn get_rightHandPseudoLocalRot() -> crate::UnityEngine::Quaternion;
        }
    }
}
