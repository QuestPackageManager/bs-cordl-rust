use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Utils+FloatContainer")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Utils", "FloatContainer", feature = "Meta+XR+ImmersiveDebugger+Utils+FloatContainer")]
    class FloatContainer: crate::Meta::XR::ImmersiveDebugger::Utils::ValueContainer_1<f32>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
