use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSignal")]
cordl_type! {
    #[il2cpp("", "ColorSignal", feature = "ColorSignal")]
    class ColorSignal: crate::GlobalNamespace::GenericSignal_1<crate::UnityEngine::Color>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
