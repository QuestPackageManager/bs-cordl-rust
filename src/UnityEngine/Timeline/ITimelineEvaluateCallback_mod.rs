use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ITimelineEvaluateCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ITimelineEvaluateCallback", feature = "UnityEngine+Timeline+ITimelineEvaluateCallback")]
    interface ITimelineEvaluateCallback, contract = ITimelineEvaluateCallback_Methods {
        methods {
            virtual(0) fn Evaluate();
        }
    }
}
