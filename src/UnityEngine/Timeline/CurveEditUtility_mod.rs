use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+CurveEditUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "CurveEditUtility", feature = "UnityEngine+Timeline+CurveEditUtility")]
    class CurveEditUtility: __il::Il2CppObject {
        methods {
            static fn CreateMatchingCurve(curve: __il::Gc<crate::UnityEngine::AnimationCurve>) -> __il::Gc<crate::UnityEngine::AnimationCurve>;
        }
    }
}
