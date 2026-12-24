use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Saber")]
cordl_type! {
    #[il2cpp("", "Saber", feature = "Saber")]
    class Saber: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _saberBladeTopTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _saberBladeBottomTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _handleTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _saberType: __il::Gc<crate::GlobalNamespace::SaberTypeObject>,
            pub _movementData: __il::Gc<crate::GlobalNamespace::SaberMovementData>,
            pub _saberBladeTopPos: crate::UnityEngine::Vector3,
            pub _saberBladeBottomPos: crate::UnityEngine::Vector3,
            pub _handlePos: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn ManualUpdate();
            ctor fn New();
            inst fn OverridePositionAndRotation(pos: crate::UnityEngine::Vector3, rot: crate::UnityEngine::Quaternion);
            inst fn _ctor() = ".ctor";
            inst fn get_bladeSpeed() -> f32;
            inst fn get_bladeSpeedForLogic() -> f32;
            inst fn get_handlePos() -> crate::UnityEngine::Vector3;
            inst fn get_movementDataForLogic() -> __il::Gc<crate::GlobalNamespace::SaberMovementData>;
            inst fn get_movementDataForVisualEffects() -> __il::Gc<crate::GlobalNamespace::SaberMovementData>;
            inst fn get_saberBladeBottomPos() -> crate::UnityEngine::Vector3;
            inst fn get_saberBladeBottomPosForLogic() -> crate::UnityEngine::Vector3;
            inst fn get_saberBladeBottomPosForVisualEffects() -> crate::UnityEngine::Vector3;
            inst fn get_saberBladeTopPos() -> crate::UnityEngine::Vector3;
            inst fn get_saberBladeTopPosForLogic() -> crate::UnityEngine::Vector3;
            inst fn get_saberBladeTopPosForVisualEffects() -> crate::UnityEngine::Vector3;
            inst fn get_saberType() -> crate::GlobalNamespace::SaberType;
        }
    }
}
