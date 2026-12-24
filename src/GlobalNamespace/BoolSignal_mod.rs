use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BoolSignal")]
cordl_type! {
    #[il2cpp("", "BoolSignal", feature = "BoolSignal")]
    class BoolSignal: crate::GlobalNamespace::GenericSignal_1<bool>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
