use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+MousePositionDebug")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "MousePositionDebug", feature = "UnityEngine+Rendering+MousePositionDebug")]
    class MousePositionDebug: __il::Il2CppObject {
        methods {
            inst fn Build();
            inst fn Cleanup();
            inst fn GetInputMousePosition() -> crate::UnityEngine::Vector2;
            inst fn GetMouseClickPosition(ScreenHeight: f32) -> crate::UnityEngine::Vector2;
            inst fn GetMousePosition(ScreenHeight: f32, sceneView: bool) -> crate::UnityEngine::Vector2;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::UnityEngine::Rendering::MousePositionDebug>;
        }
    }
}
