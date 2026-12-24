use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Utils+Vector3Container")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Utils", "Vector3Container", feature = "Meta+XR+ImmersiveDebugger+Utils+Vector3Container")]
    class Vector3Container: crate::Meta::XR::ImmersiveDebugger::Utils::ValueContainer_1<crate::UnityEngine::Vector3>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
