use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OpenBeatmapLevelDestination")]
cordl_type! {
    #[il2cpp("", "OpenBeatmapLevelDestination", feature = "OpenBeatmapLevelDestination")]
    class OpenBeatmapLevelDestination: crate::GlobalNamespace::MenuDestination {
        fields {
            pub projectPath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(projectPath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(projectPath: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
