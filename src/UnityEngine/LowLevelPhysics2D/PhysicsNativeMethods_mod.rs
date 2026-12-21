use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsNativeMethods")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsNativeMethods", feature = "UnityEngine+LowLevelPhysics2D+PhysicsNativeMethods")]
    struct PhysicsNativeMethods, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsNativeMethods+FastWriteTransformsJob")]
            pub FastWriteTransformsJob = crate::UnityEngine::LowLevelPhysics2D::PhysicsNativeMethods_FastWriteTransformsJob;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsNativeMethods+Slow3DWriteTransformsJob")]
            pub Slow3DWriteTransformsJob = crate::UnityEngine::LowLevelPhysics2D::PhysicsNativeMethods_Slow3DWriteTransformsJob;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsNativeMethods+WriteTransformTweensJob")]
            pub WriteTransformTweensJob = crate::UnityEngine::LowLevelPhysics2D::PhysicsNativeMethods_WriteTransformTweensJob;
        }
        methods {
            static fn CreateWorldTransformAccessArray(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, capacity: i32, desiredJobCount: i32);
            static fn DestroyWorldTransformAccessArray(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld);
            static fn GetWorldTransformAccessArray(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld) -> crate::UnityEngine::Jobs::TransformAccessArray;
            static fn WriteTransformTweens(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, lastSimulationTimestamp: f64, lastSimulationDeltaTime: f32, transformWriteMode: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformWriteMode, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane, transformWriteTweensBuffer: crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer);
            static fn WriteWorldTransforms(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, transformWriteMode: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformWriteMode, transformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane, eventCount: i32, transformTweening: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsNativeMethods+FastWriteTransformsJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsNativeMethods/FastWriteTransformsJob", feature = "UnityEngine+LowLevelPhysics2D+PhysicsNativeMethods+FastWriteTransformsJob")]
    struct PhysicsNativeMethods_FastWriteTransformsJob {
        implements {
            crate::UnityEngine::Jobs::IJobParallelForTransform,
        }
        fields {
            pub TransformWriteTweens: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween>,
            pub TransformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
            pub TransformTweening: bool,
        }
        methods {
            inst fn Execute(index: i32, transform: crate::UnityEngine::Jobs::TransformAccess);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsNativeMethods+Slow3DWriteTransformsJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsNativeMethods/Slow3DWriteTransformsJob", feature = "UnityEngine+LowLevelPhysics2D+PhysicsNativeMethods+Slow3DWriteTransformsJob")]
    struct PhysicsNativeMethods_Slow3DWriteTransformsJob {
        implements {
            crate::UnityEngine::Jobs::IJobParallelForTransform,
        }
        fields {
            pub TransformWriteTweens: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween>,
            pub TransformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
            pub TransformTweening: bool,
        }
        methods {
            inst fn Execute(index: i32, transform: crate::UnityEngine::Jobs::TransformAccess);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsNativeMethods+WriteTransformTweensJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsNativeMethods/WriteTransformTweensJob", feature = "UnityEngine+LowLevelPhysics2D+PhysicsNativeMethods+WriteTransformTweensJob")]
    struct PhysicsNativeMethods_WriteTransformTweensJob {
        implements {
            crate::UnityEngine::Jobs::IJobParallelForTransform,
        }
        fields {
            pub TransformWriteTweens: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween>,
            pub TransformWriteMode: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformWriteMode,
            pub TransformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
            pub InterpolationTime: f32,
            pub ExtrapolationTime: f32,
        }
        methods {
            inst fn Execute(index: i32, transform: crate::UnityEngine::Jobs::TransformAccess);
        }
    }
}
