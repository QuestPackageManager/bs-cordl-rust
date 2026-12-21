use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BoxcastCommand")]
cordl_type! {
    #[il2cpp("UnityEngine", "BoxcastCommand", feature = "UnityEngine+BoxcastCommand")]
    struct BoxcastCommand {
        fields {
            pub _center_k__BackingField: crate::UnityEngine::Vector3,
            pub _halfExtents_k__BackingField: crate::UnityEngine::Vector3,
            pub _orientation_k__BackingField: crate::UnityEngine::Quaternion,
            pub _direction_k__BackingField: crate::UnityEngine::Vector3,
            pub _distance_k__BackingField: f32,
            pub _physicsScene_k__BackingField: crate::UnityEngine::PhysicsScene,
            pub queryParameters: crate::UnityEngine::QueryParameters,
        }
        methods {
            static fn ScheduleBatch_JobHandle1(commands: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::BoxcastCommand>, results: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::RaycastHit>, minCommandsPerJob: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "ScheduleBatch";
            static fn ScheduleBatch_i32_JobHandle0(commands: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::BoxcastCommand>, results: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::RaycastHit>, minCommandsPerJob: i32, maxHits: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "ScheduleBatch";
            static fn ScheduleBoxcastBatch(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, commands: __il::Gc<__il::Il2CppObject>, commandLen: i32, result: __il::Gc<__il::Il2CppObject>, resultLen: i32, minCommandsPerJob: i32, maxHits: i32) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleBoxcastBatch_Injected(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, commands: __il::Gc<__il::Il2CppObject>, commandLen: i32, result: __il::Gc<__il::Il2CppObject>, resultLen: i32, minCommandsPerJob: i32, maxHits: i32, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            inst fn _ctor_PhysicsScene_Vector3_Quaternion_Vector3_QueryParameters_f32_1(physicsScene: crate::UnityEngine::PhysicsScene, center: crate::UnityEngine::Vector3, halfExtents: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, direction: crate::UnityEngine::Vector3, queryParameters: crate::UnityEngine::QueryParameters, distance: f32) = ".ctor";
            inst fn _ctor_PhysicsScene_Vector3_Quaternion_Vector3_f32_i32_3(physicsScene: crate::UnityEngine::PhysicsScene, center: crate::UnityEngine::Vector3, halfExtents: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, direction: crate::UnityEngine::Vector3, distance: f32, layerMask: i32) = ".ctor";
            inst fn _ctor_Vector3_Quaternion_Vector3_QueryParameters_f32_0(center: crate::UnityEngine::Vector3, halfExtents: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, direction: crate::UnityEngine::Vector3, queryParameters: crate::UnityEngine::QueryParameters, distance: f32) = ".ctor";
            inst fn _ctor_Vector3_Quaternion_Vector3_f32_i32_2(center: crate::UnityEngine::Vector3, halfExtents: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, direction: crate::UnityEngine::Vector3, distance: f32, layerMask: i32) = ".ctor";
            inst fn get_center() -> crate::UnityEngine::Vector3;
            inst fn get_direction() -> crate::UnityEngine::Vector3;
            inst fn get_distance() -> f32;
            inst fn get_halfExtents() -> crate::UnityEngine::Vector3;
            inst fn get_layerMask() -> i32;
            inst fn get_orientation() -> crate::UnityEngine::Quaternion;
            inst fn get_physicsScene() -> crate::UnityEngine::PhysicsScene;
            inst fn set_center(value: crate::UnityEngine::Vector3);
            inst fn set_direction(value: crate::UnityEngine::Vector3);
            inst fn set_distance(value: f32);
            inst fn set_halfExtents(value: crate::UnityEngine::Vector3);
            inst fn set_layerMask(value: i32);
            inst fn set_orientation(value: crate::UnityEngine::Quaternion);
            inst fn set_physicsScene(value: crate::UnityEngine::PhysicsScene);
        }
    }
}
