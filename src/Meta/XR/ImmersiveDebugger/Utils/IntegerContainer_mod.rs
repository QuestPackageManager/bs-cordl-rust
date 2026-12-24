use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Utils+IntegerContainer")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Utils", "IntegerContainer", feature = "Meta+XR+ImmersiveDebugger+Utils+IntegerContainer")]
    class IntegerContainer: crate::Meta::XR::ImmersiveDebugger::Utils::ValueContainer_1<i32>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
