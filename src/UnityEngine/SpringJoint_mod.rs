use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SpringJoint")]
cordl_type! {
    #[il2cpp("UnityEngine", "SpringJoint", feature = "UnityEngine+SpringJoint")]
    class SpringJoint: crate::UnityEngine::Joint, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_damper() -> f32;
            static fn get_damper_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_maxDistance() -> f32;
            static fn get_maxDistance_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_minDistance() -> f32;
            static fn get_minDistance_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_spring() -> f32;
            static fn get_spring_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_tolerance() -> f32;
            static fn get_tolerance_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn set_damper(value: f32);
            static fn set_damper_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_maxDistance(value: f32);
            static fn set_maxDistance_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_minDistance(value: f32);
            static fn set_minDistance_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_spring(value: f32);
            static fn set_spring_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_tolerance(value: f32);
            static fn set_tolerance_Injected(_unity_self: crate::System::IntPtr, value: f32);
        }
    }
}
