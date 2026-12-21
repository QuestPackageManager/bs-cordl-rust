use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugActionDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugActionDesc", feature = "UnityEngine+Rendering+DebugActionDesc")]
    class DebugActionDesc: __il::Il2CppObject {
        fields {
            pub buttonAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub repeatMode: crate::UnityEngine::Rendering::DebugActionRepeatMode,
            pub repeatDelay: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
