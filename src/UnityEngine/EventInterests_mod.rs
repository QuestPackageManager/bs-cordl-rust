use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventInterests")]
cordl_type! {
    #[il2cpp("UnityEngine", "EventInterests", feature = "UnityEngine+EventInterests")]
    struct EventInterests {
        fields {
            pub _wantsMouseMove_k__BackingField: bool,
            pub _wantsMouseEnterLeaveWindow_k__BackingField: bool,
            pub _wantsLessLayoutEvents_k__BackingField: bool,
        }
        methods {
            inst fn WantsEvent(_cordl_type: crate::UnityEngine::EventType) -> bool;
            inst fn WantsLayoutPass(_cordl_type: crate::UnityEngine::EventType) -> bool;
            inst fn get_wantsLessLayoutEvents() -> bool;
            inst fn get_wantsMouseEnterLeaveWindow() -> bool;
            inst fn get_wantsMouseMove() -> bool;
            inst fn set_wantsMouseEnterLeaveWindow(value: bool);
            inst fn set_wantsMouseMove(value: bool);
        }
    }
}
