use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+PackageManagerBaseAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "PackageManagerBaseAnalytic", feature = "UnityEditor+Analytics+PackageManagerBaseAnalytic")]
    class PackageManagerBaseAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase {
        fields {
            pub start_ts: i64,
            pub duration: i64,
            pub blocking: bool,
            pub package_id: __il::Gc<__il::Il2CppString>,
            pub status_code: i32,
            pub error_message: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(eventName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(eventName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
