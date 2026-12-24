use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CrashManagerSO")]
cordl_type! {
    #[il2cpp("", "CrashManagerSO", feature = "CrashManagerSO")]
    class CrashManagerSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _logString: __il::Gc<__il::Il2CppString>,
            pub _stackTrace: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn HandleLog(logString: __il::Gc<__il::Il2CppString>, stackTrace: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::LogType);
            ctor fn New();
            inst fn OnDisable();
            inst fn StartCatchingExceptions();
            inst fn _ctor() = ".ctor";
            inst fn get_logString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_stackTrace() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
