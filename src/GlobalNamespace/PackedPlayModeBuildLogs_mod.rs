use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PackedPlayModeBuildLogs")]
cordl_type! {
    #[il2cpp("", "PackedPlayModeBuildLogs", feature = "PackedPlayModeBuildLogs")]
    class PackedPlayModeBuildLogs: __il::Il2CppObject {
        fields {
            pub m_RuntimeBuildLogs: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::PackedPlayModeBuildLogs_RuntimeBuildLog>>,
        }
        types {
            #[cfg(feature = "PackedPlayModeBuildLogs+RuntimeBuildLog")]
            pub RuntimeBuildLog = crate::GlobalNamespace::PackedPlayModeBuildLogs_RuntimeBuildLog;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_RuntimeBuildLogs() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::PackedPlayModeBuildLogs_RuntimeBuildLog>>;
            inst fn set_RuntimeBuildLogs(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::PackedPlayModeBuildLogs_RuntimeBuildLog>>);
        }
    }
}
#[cfg(feature = "cordl_class_PackedPlayModeBuildLogs+RuntimeBuildLog")]
cordl_type! {
    #[il2cpp("", "PackedPlayModeBuildLogs/RuntimeBuildLog", feature = "PackedPlayModeBuildLogs+RuntimeBuildLog")]
    struct PackedPlayModeBuildLogs_RuntimeBuildLog {
        fields {
            pub Type: crate::UnityEngine::LogType,
            pub Message: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(_cordl_type: crate::UnityEngine::LogType, message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
