use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+DeferredConfig")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "DeferredConfig", feature = "UnityEngine+Rendering+Universal+Internal+DeferredConfig")]
    class DeferredConfig: __il::Il2CppObject {
        methods {
            static fn get_IsDX10() -> bool;
            static fn get_IsOpenGL() -> bool;
            static fn set_IsDX10(value: bool);
            static fn set_IsOpenGL(value: bool);
        }
    }
}
