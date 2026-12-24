use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+IInterval")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "IInterval", feature = "UnityEngine+Timeline+IInterval")]
    interface IInterval, contract = IInterval_Methods {
        methods {
            virtual(1) fn get_intervalEnd() -> i64;
            virtual(0) fn get_intervalStart() -> i64;
        }
    }
}
