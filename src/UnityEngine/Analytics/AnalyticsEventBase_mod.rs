use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+AnalyticsEventBase")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "AnalyticsEventBase", feature = "UnityEngine+Analytics+AnalyticsEventBase")]
    class AnalyticsEventBase: __il::Il2CppObject {
        fields {
            pub eventName: __il::Gc<__il::Il2CppString>,
            pub eventVersion: i32,
            pub eventPrefix: __il::Gc<__il::Il2CppString>,
            pub sendEventOptions: crate::UnityEngine::Analytics::SendEventOptions,
        }
        methods {
            ctor fn New(eventName: __il::Gc<__il::Il2CppString>, eventVersion: i32, sendEventOptions: crate::UnityEngine::Analytics::SendEventOptions, eventPrefix: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(eventName: __il::Gc<__il::Il2CppString>, eventVersion: i32, sendEventOptions: crate::UnityEngine::Analytics::SendEventOptions, eventPrefix: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
