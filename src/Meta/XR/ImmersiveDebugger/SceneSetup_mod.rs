use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+SceneSetup")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "SceneSetup", feature = "Meta+XR+ImmersiveDebugger+SceneSetup")]
    class SceneSetup: __il::Il2CppObject {
        methods {
            static fn OnLoad();
            static fn SetupImmersiveDebugger();
        }
    }
}
