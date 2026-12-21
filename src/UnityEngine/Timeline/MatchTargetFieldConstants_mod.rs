use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+MatchTargetFieldConstants")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "MatchTargetFieldConstants", feature = "UnityEngine+Timeline+MatchTargetFieldConstants")]
    class MatchTargetFieldConstants: __il::Il2CppObject {
        methods {
            static fn HasAny(me: crate::UnityEngine::Timeline::MatchTargetFields, fields: crate::UnityEngine::Timeline::MatchTargetFields) -> bool;
            static fn Toggle(me: crate::UnityEngine::Timeline::MatchTargetFields, flag: crate::UnityEngine::Timeline::MatchTargetFields) -> crate::UnityEngine::Timeline::MatchTargetFields;
        }
    }
}
