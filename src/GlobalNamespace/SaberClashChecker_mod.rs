use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberClashChecker")]
cordl_type! {
    #[il2cpp("", "SaberClashChecker", feature = "SaberClashChecker")]
    class SaberClashChecker: __il::Il2CppObject {
        fields {
            pub _sabersAreClashing: bool,
            pub _clashingPoint: crate::UnityEngine::Vector3,
            pub _leftSaber: __il::Gc<crate::GlobalNamespace::Saber>,
            pub _rightSaber: __il::Gc<crate::GlobalNamespace::Saber>,
            pub _prevGetFrameNum: i32,
        }
        consts {
            kIgnoredTime: f32 = 0.1f32;
            kMinDistanceToClash: f32 = 0.08f32;
        }
        methods {
            inst fn AreSabersClashing(clashingPoint: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            inst fn Init(saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>);
            ctor fn New();
            inst fn SegmentToSegmentDist(fromA: crate::UnityEngine::Vector3, toA: crate::UnityEngine::Vector3, fromB: crate::UnityEngine::Vector3, toB: crate::UnityEngine::Vector3, inbetweenPoint: __il::ByRefMut<crate::UnityEngine::Vector3>) -> f32;
            inst fn _ctor() = ".ctor";
        }
    }
}
