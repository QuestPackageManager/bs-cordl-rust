use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ClosestPointCommand")]
cordl_type! {
    #[il2cpp("UnityEngine", "ClosestPointCommand", feature = "UnityEngine+ClosestPointCommand")]
    struct ClosestPointCommand {
        fields {
            pub _point_k__BackingField: crate::UnityEngine::Vector3,
            pub _colliderInstanceID_k__BackingField: i32,
            pub _position_k__BackingField: crate::UnityEngine::Vector3,
            pub _rotation_k__BackingField: crate::UnityEngine::Quaternion,
            pub _scale_k__BackingField: crate::UnityEngine::Vector3,
        }
        methods {
            static fn ScheduleBatch(commands: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ClosestPointCommand>, results: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>, minCommandsPerJob: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleClosestPointCommandBatch(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, commands: __il::Gc<__il::Il2CppObject>, commandLen: i32, result: __il::Gc<__il::Il2CppObject>, resultLen: i32, minCommandsPerJob: i32) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleClosestPointCommandBatch_Injected(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, commands: __il::Gc<__il::Il2CppObject>, commandLen: i32, result: __il::Gc<__il::Il2CppObject>, resultLen: i32, minCommandsPerJob: i32, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            inst fn _ctor_Collider1(point: crate::UnityEngine::Vector3, collider: __il::Gc<crate::UnityEngine::Collider>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, scale: crate::UnityEngine::Vector3) = ".ctor";
            inst fn _ctor_i32_0(point: crate::UnityEngine::Vector3, colliderInstanceID: i32, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, scale: crate::UnityEngine::Vector3) = ".ctor";
            inst fn get_colliderInstanceID() -> i32;
            inst fn get_point() -> crate::UnityEngine::Vector3;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_rotation() -> crate::UnityEngine::Quaternion;
            inst fn get_scale() -> crate::UnityEngine::Vector3;
            inst fn set_colliderInstanceID(value: i32);
            inst fn set_point(value: crate::UnityEngine::Vector3);
            inst fn set_position(value: crate::UnityEngine::Vector3);
            inst fn set_rotation(value: crate::UnityEngine::Quaternion);
            inst fn set_scale(value: crate::UnityEngine::Vector3);
        }
    }
}
