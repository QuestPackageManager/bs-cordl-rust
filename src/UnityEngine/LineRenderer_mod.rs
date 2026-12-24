use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LineRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine", "LineRenderer", feature = "UnityEngine+LineRenderer")]
    class LineRenderer: crate::UnityEngine::Renderer, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn SetPosition(index: i32, position: crate::UnityEngine::Vector3);
            static fn SetPosition_Injected(_unity_self: crate::System::IntPtr, index: i32, position: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn _ctor() = ".ctor";
            inst fn get_startWidth() -> f32;
            static fn get_startWidth_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn set_endWidth(value: f32);
            static fn set_endWidth_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_positionCount(value: i32);
            static fn set_positionCount_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_startWidth(value: f32);
            static fn set_startWidth_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_useWorldSpace(value: bool);
            static fn set_useWorldSpace_Injected(_unity_self: crate::System::IntPtr, value: bool);
        }
    }
}
