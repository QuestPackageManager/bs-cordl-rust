use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AutoSetupData")]
cordl_type! {
    #[il2cpp("", "AutoSetupData", feature = "AutoSetupData")]
    class AutoSetupData: __il::Il2CppObject {
        fields {
            pub selectBasedOnSuggestions: bool,
            pub autoStartWhenAllReady: bool,
            pub forceAutoStartAfterSongSelection: bool,
            pub randomSongIfNoneSuggested: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
