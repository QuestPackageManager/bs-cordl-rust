use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+ColocationDebuggingOptions")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "ColocationDebuggingOptions", feature = "Meta+XR+MultiplayerBlocks+Shared+ColocationDebuggingOptions")]
    class ColocationDebuggingOptions: __il::Il2CppObject {
        fields {
            pub visualizeAlignmentAnchor: bool,
            pub enableVerboseLogging: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
