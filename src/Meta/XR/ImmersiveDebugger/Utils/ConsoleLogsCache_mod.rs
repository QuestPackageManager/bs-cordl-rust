use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Utils+ConsoleLogsCache")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Utils", "ConsoleLogsCache", feature = "Meta+XR+ImmersiveDebugger+Utils+ConsoleLogsCache")]
    class ConsoleLogsCache: __il::Il2CppObject {
        methods {
            static fn ConsumeStartupLogs(logProcessor: __il::Gc<crate::System::Action_3<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>, crate::UnityEngine::LogType>>);
            static fn EnqueueLogEntry(logString: __il::Gc<__il::Il2CppString>, stackTrace: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::LogType);
            static fn OnApplicationQuitting();
            static fn OnLoad();
            static fn StartCachingLogs();
        }
    }
}
