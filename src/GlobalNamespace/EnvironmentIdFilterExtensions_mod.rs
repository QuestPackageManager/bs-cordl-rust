use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentIdFilterExtensions")]
cordl_type! {
    #[il2cpp("", "EnvironmentIdFilterExtensions", feature = "EnvironmentIdFilterExtensions")]
    class EnvironmentIdFilterExtensions: __il::Il2CppObject {
        methods {
            static fn ShouldExcludeMultiplayer(filter: crate::GlobalNamespace::EnvironmentIdFilter) -> bool;
            static fn ShouldExcludeTutorial(filter: crate::GlobalNamespace::EnvironmentIdFilter) -> bool;
        }
    }
}
