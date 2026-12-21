use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsEvents")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsEvents", feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents")]
    struct PhysicsEvents, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+BodyUpdateEvent")]
            pub BodyUpdateEvent = crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_BodyUpdateEvent;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+ContactBeginEvent")]
            pub ContactBeginEvent = crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactBeginEvent;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+ContactEndEvent")]
            pub ContactEndEvent = crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactEndEvent;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+ContactFilterEvent")]
            pub ContactFilterEvent = crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactFilterEvent;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+JointThresholdEvent")]
            pub JointThresholdEvent = crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_JointThresholdEvent;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+PreSimulateEventHandler")]
            pub PreSimulateEventHandler = crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_PreSimulateEventHandler;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+PreSolveEvent")]
            pub PreSolveEvent = crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_PreSolveEvent;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+TriggerBeginEvent")]
            pub TriggerBeginEvent = crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerBeginEvent;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+TriggerEndEvent")]
            pub TriggerEndEvent = crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerEndEvent;
        }
        methods {
            static fn InvokePostSimulate(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, deltaTime: f32);
            static fn InvokePreSimulate(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, deltaTime: f32);
            static fn SendBodyUpdateCallbacks(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld);
            static fn SendContactCallbacks(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld);
            static fn SendContactFilterCallback(callbackTarget: __il::Gc<__il::Il2CppObject>, contactFilterEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactFilterEvent) -> bool;
            static fn SendJointThresholdCallbacks(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld);
            static fn SendPreSolveCallback(callbackTarget: __il::Gc<__il::Il2CppObject>, preSolveEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_PreSolveEvent) -> bool;
            static fn SendTriggerCallbacks(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsEvents+BodyUpdateEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsEvents/BodyUpdateEvent", feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+BodyUpdateEvent")]
    struct PhysicsEvents_BodyUpdateEvent {
        fields {
            pub m_UserData: crate::System::IntPtr,
            pub m_Transform: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
            pub m_Body: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
            pub m_FellAsleep: bool,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_body() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsBody;
            inst fn get_fellAsleep() -> bool;
            inst fn get_transform() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsEvents+ContactBeginEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsEvents/ContactBeginEvent", feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+ContactBeginEvent")]
    struct PhysicsEvents_ContactBeginEvent {
        fields {
            pub m_ShapeA: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
            pub m_ShapeB: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
            pub m_ContactId: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactId,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_contactId() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactId;
            inst fn get_shapeA() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape;
            inst fn get_shapeB() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsEvents+ContactEndEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsEvents/ContactEndEvent", feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+ContactEndEvent")]
    struct PhysicsEvents_ContactEndEvent {
        fields {
            pub m_ShapeA: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
            pub m_ShapeB: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
            pub m_ContactId: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactId,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_contactId() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactId;
            inst fn get_shapeA() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape;
            inst fn get_shapeB() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsEvents+ContactFilterEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsEvents/ContactFilterEvent", feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+ContactFilterEvent")]
    struct PhysicsEvents_ContactFilterEvent {
        fields {
            pub m_PhysicsWorld: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
            pub m_ShapeA: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
            pub m_ShapeB: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_physicsWorld() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld;
            inst fn get_shapeA() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape;
            inst fn get_shapeB() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsEvents+JointThresholdEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsEvents/JointThresholdEvent", feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+JointThresholdEvent")]
    struct PhysicsEvents_JointThresholdEvent {
        fields {
            pub m_Joint: crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint,
            pub m_UserData: crate::System::IntPtr,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_joint() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsEvents+PreSimulateEventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsEvents/PreSimulateEventHandler", feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+PreSimulateEventHandler")]
    class PhysicsEvents_PreSimulateEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld, deltaTime: f32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsEvents+PreSolveEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsEvents/PreSolveEvent", feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+PreSolveEvent")]
    struct PhysicsEvents_PreSolveEvent {
        fields {
            pub m_PhysicsWorld: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
            pub m_ShapeA: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
            pub m_ShapeB: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
            pub m_Point: crate::UnityEngine::Vector2,
            pub m_Normal: crate::UnityEngine::Vector2,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_normal() -> crate::UnityEngine::Vector2;
            inst fn get_physicsWorld() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld;
            inst fn get_point() -> crate::UnityEngine::Vector2;
            inst fn get_shapeA() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape;
            inst fn get_shapeB() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsEvents+TriggerBeginEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsEvents/TriggerBeginEvent", feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+TriggerBeginEvent")]
    struct PhysicsEvents_TriggerBeginEvent {
        fields {
            pub m_TriggerShape: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
            pub m_VisitorShape: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_triggerShape() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape;
            inst fn get_visitorShape() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsEvents+TriggerEndEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsEvents/TriggerEndEvent", feature = "UnityEngine+LowLevelPhysics2D+PhysicsEvents+TriggerEndEvent")]
    struct PhysicsEvents_TriggerEndEvent {
        fields {
            pub m_TriggerShape: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
            pub m_VisitorShape: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_triggerShape() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape;
            inst fn get_visitorShape() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape;
        }
    }
}
