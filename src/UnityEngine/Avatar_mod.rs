use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Avatar")]
cordl_type! {
    #[il2cpp("UnityEngine", "Avatar", feature = "UnityEngine+Avatar")]
    class Avatar: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            inst fn GetAxisLength(humanId: i32) -> f32;
            inst fn GetLimitSign(humanId: i32) -> crate::UnityEngine::Vector3;
            inst fn GetPostRotation(humanId: i32) -> crate::UnityEngine::Quaternion;
            inst fn GetPreRotation(humanId: i32) -> crate::UnityEngine::Quaternion;
            inst fn GetZYPostQ(humanId: i32, parentQ: crate::UnityEngine::Quaternion, q: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Quaternion;
            inst fn GetZYRoll(humanId: i32, uvw: crate::UnityEngine::Vector3) -> crate::UnityEngine::Quaternion;
            inst fn Internal_GetAxisLength(humanId: i32) -> f32;
            static fn Internal_GetAxisLength_Injected(_unity_self: crate::System::IntPtr, humanId: i32) -> f32;
            inst fn Internal_GetLimitSign(humanId: i32) -> crate::UnityEngine::Vector3;
            static fn Internal_GetLimitSign_Injected(_unity_self: crate::System::IntPtr, humanId: i32, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn Internal_GetPostRotation(humanId: i32) -> crate::UnityEngine::Quaternion;
            static fn Internal_GetPostRotation_Injected(_unity_self: crate::System::IntPtr, humanId: i32, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            inst fn Internal_GetPreRotation(humanId: i32) -> crate::UnityEngine::Quaternion;
            static fn Internal_GetPreRotation_Injected(_unity_self: crate::System::IntPtr, humanId: i32, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            inst fn Internal_GetZYPostQ(humanId: i32, parentQ: crate::UnityEngine::Quaternion, q: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Quaternion;
            static fn Internal_GetZYPostQ_Injected(_unity_self: crate::System::IntPtr, humanId: i32, parentQ: __il::ByRef<crate::UnityEngine::Quaternion>, q: __il::ByRef<crate::UnityEngine::Quaternion>, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            inst fn Internal_GetZYRoll(humanId: i32, uvw: crate::UnityEngine::Vector3) -> crate::UnityEngine::Quaternion;
            static fn Internal_GetZYRoll_Injected(_unity_self: crate::System::IntPtr, humanId: i32, uvw: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            ctor fn New();
            inst fn SetMuscleMinMax(muscleId: i32, min: f32, max: f32);
            static fn SetMuscleMinMax_Injected(_unity_self: crate::System::IntPtr, muscleId: i32, min: f32, max: f32);
            inst fn SetParameter(parameterId: i32, value: f32);
            static fn SetParameter_Injected(_unity_self: crate::System::IntPtr, parameterId: i32, value: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_humanDescription() -> crate::UnityEngine::HumanDescription;
            static fn get_humanDescription_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::HumanDescription>);
            inst fn get_isHuman() -> bool;
            static fn get_isHuman_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isValid() -> bool;
            static fn get_isValid_Injected(_unity_self: crate::System::IntPtr) -> bool;
        }
    }
}
