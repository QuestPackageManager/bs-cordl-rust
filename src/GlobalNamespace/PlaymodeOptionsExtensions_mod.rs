use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlaymodeOptionsExtensions")]
cordl_type! {
    #[il2cpp("", "PlaymodeOptionsExtensions", feature = "PlaymodeOptionsExtensions")]
    class PlaymodeOptionsExtensions: __il::Il2CppObject {
        methods {
            static fn IsRecorderActive(playmodeOptions: crate::GlobalNamespace::PlaymodeOptions) -> bool;
        }
    }
}
