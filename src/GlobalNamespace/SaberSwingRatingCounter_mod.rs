use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberSwingRatingCounter")]
cordl_type! {
    #[il2cpp("", "SaberSwingRatingCounter", feature = "SaberSwingRatingCounter")]
    class SaberSwingRatingCounter: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ISaberMovementDataProcessor,
            crate::GlobalNamespace::ISaberSwingRatingCounter,
        }
        fields {
            pub _saberMovementData: __il::Gc<crate::GlobalNamespace::ISaberMovementData>,
            pub _cutPlaneNormal: crate::UnityEngine::Vector3,
            pub _cutTime: f32,
            pub _afterCutRating: f32,
            pub _beforeCutRating: f32,
            pub _notePlane: crate::UnityEngine::Plane,
            pub _notePlaneWasCut: bool,
            pub _noteForward: crate::UnityEngine::Vector3,
            pub _rateBeforeCut: bool,
            pub _rateAfterCut: bool,
            pub _didChangeReceivers: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounterDidChangeReceiver>>>,
            pub _didFinishReceivers: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounterDidFinishReceiver>>>,
            pub _notePlaneCenter: crate::UnityEngine::Vector3,
            pub _beforeCutTopPos: crate::UnityEngine::Vector3,
            pub _beforeCutBottomPos: crate::UnityEngine::Vector3,
            pub _afterCutTopPos: crate::UnityEngine::Vector3,
            pub _afterCutBottomPos: crate::UnityEngine::Vector3,
            pub _newPlaneNormal: crate::UnityEngine::Vector3,
            pub _cutTopPos: crate::UnityEngine::Vector3,
            pub _cutBottomPos: crate::UnityEngine::Vector3,
            pub _finished: bool,
        }
        methods {
            inst fn DrawGizmos();
            inst fn Finish();
            inst fn Init(saberMovementData: __il::Gc<crate::GlobalNamespace::ISaberMovementData>, notePosition: crate::UnityEngine::Vector3, noteRotation: crate::UnityEngine::Quaternion, rateBeforeCut: bool, rateAfterCut: bool);
            ctor fn New();
            inst fn ProcessNewData(newData: crate::GlobalNamespace::BladeMovementDataElement, prevData: crate::GlobalNamespace::BladeMovementDataElement, prevDataAreValid: bool);
            inst fn RegisterDidChangeReceiver(receiver: __il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounterDidChangeReceiver>);
            inst fn RegisterDidFinishReceiver(receiver: __il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounterDidFinishReceiver>);
            inst fn UnregisterDidChangeReceiver(receiver: __il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounterDidChangeReceiver>);
            inst fn UnregisterDidFinishReceiver(receiver: __il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounterDidFinishReceiver>);
            inst fn _ctor() = ".ctor";
            inst fn get_afterCutRating() -> f32;
            inst fn get_beforeCutRating() -> f32;
        }
    }
}
