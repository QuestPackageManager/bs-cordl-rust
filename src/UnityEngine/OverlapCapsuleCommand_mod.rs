use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+OverlapCapsuleCommand")]
cordl_type! {
    #[il2cpp("UnityEngine", "OverlapCapsuleCommand", feature = "UnityEngine+OverlapCapsuleCommand")]
    struct OverlapCapsuleCommand {
        fields {
            pub _point0_k__BackingField: crate::UnityEngine::Vector3,
            pub _point1_k__BackingField: crate::UnityEngine::Vector3,
            pub _radius_k__BackingField: f32,
            pub _physicsScene_k__BackingField: crate::UnityEngine::PhysicsScene,
            pub queryParameters: crate::UnityEngine::QueryParameters,
        }
        methods {
            static fn ScheduleBatch(commands: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::OverlapCapsuleCommand>, results: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::ColliderHit>, minCommandsPerJob: i32, maxHits: i32, dependsOn: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleOverlapCapsuleBatch(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, commands: __il::Gc<__il::Il2CppObject>, commandLen: i32, result: __il::Gc<__il::Il2CppObject>, resultLen: i32, minCommandsPerJob: i32, maxHits: i32) -> crate::Unity::Jobs::JobHandle;
            static fn ScheduleOverlapCapsuleBatch_Injected(parameters: __il::ByRefMut<crate::Unity::Jobs::LowLevel::Unsafe::JobsUtility_JobScheduleParameters>, commands: __il::Gc<__il::Il2CppObject>, commandLen: i32, result: __il::Gc<__il::Il2CppObject>, resultLen: i32, minCommandsPerJob: i32, maxHits: i32, ret: __il::ByRefMut<crate::Unity::Jobs::JobHandle>);
            inst fn _ctor_PhysicsScene_Vector3_f32_QueryParameters1(physicsScene: crate::UnityEngine::PhysicsScene, point0: crate::UnityEngine::Vector3, point1: crate::UnityEngine::Vector3, radius: f32, queryParameters: crate::UnityEngine::QueryParameters) = ".ctor";
            inst fn _ctor_Vector3_f32_QueryParameters0(point0: crate::UnityEngine::Vector3, point1: crate::UnityEngine::Vector3, radius: f32, queryParameters: crate::UnityEngine::QueryParameters) = ".ctor";
            inst fn get_physicsScene() -> crate::UnityEngine::PhysicsScene;
            inst fn get_point0() -> crate::UnityEngine::Vector3;
            inst fn get_point1() -> crate::UnityEngine::Vector3;
            inst fn get_radius() -> f32;
            inst fn set_physicsScene(value: crate::UnityEngine::PhysicsScene);
            inst fn set_point0(value: crate::UnityEngine::Vector3);
            inst fn set_point1(value: crate::UnityEngine::Vector3);
            inst fn set_radius(value: f32);
        }
    }
}
