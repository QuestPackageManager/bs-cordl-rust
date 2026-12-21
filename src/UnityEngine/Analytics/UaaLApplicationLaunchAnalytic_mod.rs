use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+UaaLApplicationLaunchAnalytic")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "UaaLApplicationLaunchAnalytic", feature = "UnityEngine+Analytics+UaaLApplicationLaunchAnalytic")]
    class UaaLApplicationLaunchAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase, fields_at = 0x2c {
        fields {
            pub launch_type: i32,
            pub launch_process_type: i32,
        }
        methods {
            static fn CreateUaaLApplicationLaunchAnalytic() -> __il::Gc<crate::UnityEngine::Analytics::UaaLApplicationLaunchAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
