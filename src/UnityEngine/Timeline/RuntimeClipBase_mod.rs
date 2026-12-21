use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+RuntimeClipBase")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "RuntimeClipBase", feature = "UnityEngine+Timeline+RuntimeClipBase")]
    class RuntimeClipBase: crate::UnityEngine::Timeline::RuntimeElement {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_duration() -> f64;
            virtual(7) fn get_intervalEnd() -> i64;
            virtual(6) fn get_intervalStart() -> i64;
            virtual(11) fn get_start() -> f64;
        }
    }
}
