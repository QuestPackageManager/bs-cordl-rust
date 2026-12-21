use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+OverlapBoxCommand")]
cordl_type! {
    #[il2cpp("UnityEngine", "OverlapBoxCommand", feature = "UnityEngine+OverlapBoxCommand")]
    struct OverlapBoxCommand {
        fields {
            pub _center_k__BackingField: crate::UnityEngine::Vector3,
            pub _halfExtents_k__BackingField: crate::UnityEngine::Vector3,
            pub _orientation_k__BackingField: crate::UnityEngine::Quaternion,
            pub _physicsScene_k__BackingField: crate::UnityEngine::PhysicsScene,
            pub queryParameters: crate::UnityEngine::QueryParameters,
        }
        methods {
            static fn ScheduleBatch(commands: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::OverlapBoxCommand>, results: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ColliderHit>, minCommandsPerJob: i32, maxHits: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleOverlapBoxBatch(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, commands: __il::Gc<__il::Il2CppObject>, commandLen: i32, result: __il::Gc<__il::Il2CppObject>, resultLen: i32, minCommandsPerJob: i32, maxHits: i32) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleOverlapBoxBatch_Injected(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, commands: __il::Gc<__il::Il2CppObject>, commandLen: i32, result: __il::Gc<__il::Il2CppObject>, resultLen: i32, minCommandsPerJob: i32, maxHits: i32, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            inst fn _ctor_PhysicsScene_Vector3_Quaternion_QueryParameters1(physicsScene: crate::UnityEngine::PhysicsScene, center: crate::UnityEngine::Vector3, halfExtents: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, queryParameters: crate::UnityEngine::QueryParameters) = ".ctor";
            inst fn _ctor_Vector3_Quaternion_QueryParameters0(center: crate::UnityEngine::Vector3, halfExtents: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, queryParameters: crate::UnityEngine::QueryParameters) = ".ctor";
            inst fn get_center() -> crate::UnityEngine::Vector3;
            inst fn get_halfExtents() -> crate::UnityEngine::Vector3;
            inst fn get_orientation() -> crate::UnityEngine::Quaternion;
            inst fn get_physicsScene() -> crate::UnityEngine::PhysicsScene;
            inst fn set_center(value: crate::UnityEngine::Vector3);
            inst fn set_halfExtents(value: crate::UnityEngine::Vector3);
            inst fn set_orientation(value: crate::UnityEngine::Quaternion);
            inst fn set_physicsScene(value: crate::UnityEngine::PhysicsScene);
        }
    }
}
