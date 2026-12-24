use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatSignal")]
cordl_type! {
    #[il2cpp("", "FloatSignal", feature = "FloatSignal")]
    class FloatSignal: crate::GlobalNamespace::GenericSignal_1<f32>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
