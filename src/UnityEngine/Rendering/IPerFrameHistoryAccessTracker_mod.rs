use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IPerFrameHistoryAccessTracker")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IPerFrameHistoryAccessTracker", feature = "UnityEngine+Rendering+IPerFrameHistoryAccessTracker")]
    interface IPerFrameHistoryAccessTracker, contract = IPerFrameHistoryAccessTracker_Methods {
        methods {
            virtual(0) fn RequestAccess<Type>();
        }
    }
}
