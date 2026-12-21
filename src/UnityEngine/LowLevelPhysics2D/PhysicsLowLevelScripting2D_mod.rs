use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsLowLevelScripting2D", feature = "UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D")]
    class PhysicsLowLevelScripting2D: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer")]
            pub PhysicsBuffer = crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer;
        }
        methods {
            static fn DistanceJoint_GetDefaultDefinition(useSettings: bool) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition;
            static fn DistanceJoint_GetDefaultDefinition_Injected(useSettings: bool, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition>);
            static fn FixedJoint_GetDefaultDefinition(useSettings: bool) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsFixedJointDefinition;
            static fn FixedJoint_GetDefaultDefinition_Injected(useSettings: bool, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsFixedJointDefinition>);
            static fn HingeJoint_GetDefaultDefinition(useSettings: bool) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsHingeJointDefinition;
            static fn HingeJoint_GetDefaultDefinition_Injected(useSettings: bool, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsHingeJointDefinition>);
            static fn PhysicsAABB_IsValid(aabb: crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB) -> bool;
            static fn PhysicsAABB_IsValid_Injected(aabb: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB>) -> bool;
            static fn PhysicsBody_GetBodyType(body: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyType;
            static fn PhysicsBody_GetBodyType_Injected(body: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody>) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyType;
            static fn PhysicsBody_GetCallbackTarget(body: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody) -> __il::Gc<__il::Il2CppObject>;
            static fn PhysicsBody_GetCallbackTarget_Injected(body: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody>) -> __il::Gc<__il::Il2CppObject>;
            static fn PhysicsBody_GetDefaultDefinition(useSettings: bool) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsBodyDefinition;
            static fn PhysicsBody_GetDefaultDefinition_Injected(useSettings: bool, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsBodyDefinition>);
            static fn PhysicsBody_IsValid(body: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody) -> bool;
            static fn PhysicsBody_IsValid_Injected(body: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody>) -> bool;
            static fn PhysicsChain_GetDefaultDefinition(useSettings: bool) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsChainDefinition;
            static fn PhysicsChain_GetDefaultDefinition_Injected(useSettings: bool, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsChainDefinition>);
            static fn PhysicsContactId_IsValid(contactId: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactId) -> bool;
            static fn PhysicsContactId_IsValid_Injected(contactId: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactId>) -> bool;
            static fn PhysicsGlobal_GetBypassLowLevel() -> bool;
            static fn PhysicsGlobal_IsRenderingAllowed() -> bool;
            static fn PhysicsGlobal_PopulateWorldTransformWrite(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, transformAccessArrayIntPtr: crate::System::IntPtr, transformWriteTweensArray: crate::System::Span_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween>) -> i32;
            static fn PhysicsGlobal_PopulateWorldTransformWrite_Injected(world: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>, transformAccessArrayIntPtr: crate::System::IntPtr, transformWriteTweensArray: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            static fn PhysicsJoint_GetCallbackTarget(joint: crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint) -> __il::Gc<__il::Il2CppObject>;
            static fn PhysicsJoint_GetCallbackTarget_Injected(joint: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint>) -> __il::Gc<__il::Il2CppObject>;
            static fn PhysicsJoint_GetJointType(joint: crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint_JointType;
            static fn PhysicsJoint_GetJointType_Injected(joint: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint>) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint_JointType;
            static fn PhysicsJoint_IsValid(joint: crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint) -> bool;
            static fn PhysicsJoint_IsValid_Injected(joint: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint>) -> bool;
            static fn PhysicsMath_Atan2(y: f32, x: f32) -> f32;
            static fn PhysicsRotate_CreateAngle(angle: f32) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate;
            static fn PhysicsRotate_CreateAngle_Injected(angle: f32, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate>);
            static fn PhysicsRotate_GetAngle(rotate: crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate) -> f32;
            static fn PhysicsRotate_GetAngle_Injected(rotate: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate>) -> f32;
            static fn PhysicsRotate_IsValid(rotation: crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate) -> bool;
            static fn PhysicsRotate_IsValid_Injected(rotation: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate>) -> bool;
            static fn PhysicsShape_GetCallbackTarget(shape: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape) -> __il::Gc<__il::Il2CppObject>;
            static fn PhysicsShape_GetCallbackTarget_Injected(shape: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsShape>) -> __il::Gc<__il::Il2CppObject>;
            static fn PhysicsShape_GetDefaultDefinition(useSettings: bool) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShapeDefinition;
            static fn PhysicsShape_GetDefaultDefinition_Injected(useSettings: bool, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsShapeDefinition>);
            static fn PhysicsShape_GetDefaultSurfaceMaterial() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial;
            static fn PhysicsShape_GetDefaultSurfaceMaterial_Injected(ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial>);
            static fn PhysicsShape_GetShapeType(shape: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ShapeType;
            static fn PhysicsShape_GetShapeType_Injected(shape: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsShape>) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ShapeType;
            static fn PhysicsShape_IsValid(shape: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape) -> bool;
            static fn PhysicsShape_IsValid_Injected(shape: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsShape>) -> bool;
            static fn PhysicsWorld_DrawAllWorlds(drawAABB: crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB);
            static fn PhysicsWorld_DrawAllWorlds_Injected(drawAABB: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB>);
            static fn PhysicsWorld_GetBodyUpdateCallbackTargets(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, allocator: crate::Unity::Collections::Allocator) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets;
            static fn PhysicsWorld_GetBodyUpdateCallbackTargets_Injected(world: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>, allocator: crate::Unity::Collections::Allocator, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets>);
            static fn PhysicsWorld_GetContactCallbackTargets(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, allocator: crate::Unity::Collections::Allocator) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets;
            static fn PhysicsWorld_GetContactCallbackTargets_Injected(world: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>, allocator: crate::Unity::Collections::Allocator, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets>);
            static fn PhysicsWorld_GetDefaultDefinition(useSettings: bool) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldDefinition;
            static fn PhysicsWorld_GetDefaultDefinition_Injected(useSettings: bool, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldDefinition>);
            static fn PhysicsWorld_GetJointThresholdCallbackTargets(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, allocator: crate::Unity::Collections::Allocator) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets;
            static fn PhysicsWorld_GetJointThresholdCallbackTargets_Injected(world: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>, allocator: crate::Unity::Collections::Allocator, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets>);
            static fn PhysicsWorld_GetRenderMaterial(editorResourceName: __il::Gc<__il::Il2CppString>, playerResourceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Material>;
            static fn PhysicsWorld_GetRenderMaterial_Injected(editorResourceName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, playerResourceName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::System::IntPtr;
            static fn PhysicsWorld_GetTriggerCallbackTargets(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, allocator: crate::Unity::Collections::Allocator) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets;
            static fn PhysicsWorld_GetTriggerCallbackTargets_Injected(world: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>, allocator: crate::Unity::Collections::Allocator, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets>);
            static fn PhysicsWorld_IsValid(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld) -> bool;
            static fn PhysicsWorld_IsValid_Injected(world: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>) -> bool;
            static fn PhysicsWorld_SetTransformWriteTweens(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, transformWriteTweens: crate::System::ReadOnlySpan_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween>);
            static fn PhysicsWorld_SetTransformWriteTweens_Injected(world: __il::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>, transformWriteTweens: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn RelativeJoint_GetDefaultDefinition(useSettings: bool) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsRelativeJointDefinition;
            static fn RelativeJoint_GetDefaultDefinition_Injected(useSettings: bool, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsRelativeJointDefinition>);
            static fn SliderJoint_GetDefaultDefinition(useSettings: bool) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsSliderJointDefinition;
            static fn SliderJoint_GetDefaultDefinition_Injected(useSettings: bool, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsSliderJointDefinition>);
            static fn WheelJoint_GetDefaultDefinition(useSettings: bool) -> crate::UnityEngine::LowLevelPhysics2D::PhysicsWheelJointDefinition;
            static fn WheelJoint_GetDefaultDefinition_Injected(useSettings: bool, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsWheelJointDefinition>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsLowLevelScripting2D/PhysicsBuffer", feature = "UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer")]
    struct PhysicsLowLevelScripting2D_PhysicsBuffer {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Buffer: crate::System::IntPtr,
            pub m_Size: i32,
            pub m_Allocator: crate::Unity::Collections::Allocator,
        }
        methods {
            inst fn Dispose();
            inst fn ToNativeArray<T>() -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn ToReadOnlySpan<T>() -> crate::System::ReadOnlySpan_1<T>;
            inst fn ToSpan<T>() -> crate::System::Span_1<T>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsEmpty() -> bool;
        }
    }
}
