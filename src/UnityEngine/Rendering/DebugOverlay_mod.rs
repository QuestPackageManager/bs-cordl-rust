use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugOverlay")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugOverlay", feature = "UnityEngine+Rendering+DebugOverlay")]
    class DebugOverlay: __il::Il2CppObject {
        fields {
            pub _x_k__BackingField: i32,
            pub _y_k__BackingField: i32,
            pub _overlaySize_k__BackingField: i32,
            pub m_InitialPositionX: i32,
            pub m_ScreenWidth: i32,
        }
        methods {
            ctor fn New();
            inst fn Next(aspect: f32) -> crate::UnityEngine::Rect;
            inst fn SetViewport(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn StartOverlay(initialX: i32, initialY: i32, overlaySize: i32, screenWidth: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_overlaySize() -> i32;
            inst fn get_x() -> i32;
            inst fn get_y() -> i32;
            inst fn set_overlaySize(value: i32);
            inst fn set_x(value: i32);
            inst fn set_y(value: i32);
        }
    }
}
