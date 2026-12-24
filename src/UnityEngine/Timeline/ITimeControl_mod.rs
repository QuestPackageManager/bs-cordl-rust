use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ITimeControl")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ITimeControl", feature = "UnityEngine+Timeline+ITimeControl")]
    interface ITimeControl, contract = ITimeControl_Methods {
        methods {
            virtual(1) fn OnControlTimeStart();
            virtual(2) fn OnControlTimeStop();
            virtual(0) fn SetTime(_cordl_time: f64);
        }
    }
}
