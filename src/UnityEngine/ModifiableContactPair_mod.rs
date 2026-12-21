use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ModifiableContactPair")]
cordl_type! {
    #[il2cpp("UnityEngine", "ModifiableContactPair", feature = "UnityEngine+ModifiableContactPair")]
    struct ModifiableContactPair {
        fields {
            pub actor: crate::System::IntPtr,
            pub otherActor: crate::System::IntPtr,
            pub shape: crate::System::IntPtr,
            pub otherShape: crate::System::IntPtr,
            pub rotation: crate::UnityEngine::Quaternion,
            pub position: crate::UnityEngine::Vector3,
            pub otherRotation: crate::UnityEngine::Quaternion,
            pub otherPosition: crate::UnityEngine::Vector3,
            pub numContacts: i32,
            pub contacts: crate::System::IntPtr,
        }
        methods {
            static fn GetActorAngularVelocity(actorPtr: crate::System::IntPtr) -> crate::UnityEngine::Vector3;
            static fn GetActorAngularVelocity_Injected(actorPtr: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn GetActorLinearVelocity(actorPtr: crate::System::IntPtr) -> crate::UnityEngine::Vector3;
            static fn GetActorLinearVelocity_Injected(actorPtr: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn GetBounciness(i: i32) -> f32;
            inst fn GetContact(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetContactPatch() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetDynamicFriction(i: i32) -> f32;
            inst fn GetFaceIndex(i: i32) -> u32;
            inst fn GetMaxImpulse(i: i32) -> f32;
            inst fn GetNormal(i: i32) -> crate::UnityEngine::Vector3;
            inst fn GetPoint(i: i32) -> crate::UnityEngine::Vector3;
            inst fn GetSeparation(i: i32) -> f32;
            inst fn GetStaticFriction(i: i32) -> f32;
            inst fn GetTargetVelocity(i: i32) -> crate::UnityEngine::Vector3;
            inst fn IgnoreContact(i: i32);
            static fn ResolveActorToInstanceID(actorPtr: crate::System::IntPtr) -> i32;
            static fn ResolveShapeToInstanceID(shapePtr: crate::System::IntPtr) -> i32;
            inst fn SetBounciness(i: i32, bounciness: f32);
            inst fn SetDynamicFriction(i: i32, dynamicFriction: f32);
            inst fn SetMaxImpulse(i: i32, value: f32);
            inst fn SetNormal(i: i32, normal: crate::UnityEngine::Vector3);
            inst fn SetPoint(i: i32, v: crate::UnityEngine::Vector3);
            inst fn SetSeparation(i: i32, separation: f32);
            inst fn SetStaticFriction(i: i32, staticFriction: f32);
            inst fn SetTargetVelocity(i: i32, velocity: crate::UnityEngine::Vector3);
            static fn TranslateTriangleIndex(shapePtr: crate::System::IntPtr, rawIndex: u32) -> u32;
            inst fn get_bodyAngularVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_bodyInstanceID() -> i32;
            inst fn get_bodyVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_colliderInstanceID() -> i32;
            inst fn get_contactCount() -> i32;
            inst fn get_massProperties() -> crate::UnityEngine::ModifiableMassProperties;
            inst fn get_otherBodyAngularVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_otherBodyInstanceID() -> i32;
            inst fn get_otherBodyVelocity() -> crate::UnityEngine::Vector3;
            inst fn get_otherColliderInstanceID() -> i32;
            inst fn set_massProperties(value: crate::UnityEngine::ModifiableMassProperties);
        }
    }
}
