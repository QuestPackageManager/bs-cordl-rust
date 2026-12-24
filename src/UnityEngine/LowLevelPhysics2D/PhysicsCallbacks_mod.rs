use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks")]
    struct PhysicsCallbacks, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets")]
            pub BodyUpdateCallbackTargets = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets")]
            pub ContactCallbackTargets = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IBodyUpdateCallback")]
            IBodyUpdateCallback = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IBodyUpdateCallback;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactCallback")]
            IContactCallback = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactFilterCallback")]
            IContactFilterCallback = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactFilterCallback;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IJointThresholdCallback")]
            IJointThresholdCallback = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IJointThresholdCallback;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IPreSolveCallback")]
            IPreSolveCallback = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IPreSolveCallback;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ITriggerCallback")]
            ITriggerCallback = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets")]
            pub JointThresholdCallbackTargets = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets")]
            pub TriggerCallbackTargets = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/BodyUpdateCallbackTargets", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets")]
    struct PhysicsCallbacks_BodyUpdateCallbackTargets {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_BodyUpdateCallbackTargets: crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets+BodyUpdateTarget")]
            pub BodyUpdateTarget = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget;
        }
        methods {
            inst fn Dispose();
            inst fn get_bodyUpdateCallbackTargets() -> crate::System::ReadOnlySpan_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets+BodyUpdateTarget"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/BodyUpdateCallbackTargets/BodyUpdateTarget", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets+BodyUpdateTarget")]
    struct PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget {
        fields {
            pub m_BodyUpdateEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_BodyUpdateEvent,
        }
        methods {
            inst fn get_bodyTarget() -> __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IBodyUpdateCallback>;
            inst fn get_bodyUpdateEvent() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_BodyUpdateEvent;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/ContactCallbackTargets", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets")]
    struct PhysicsCallbacks_ContactCallbackTargets {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_BeginCallbackTargets: crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
            pub m_EndCallbackTargets: crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactBeginTarget")]
            pub ContactBeginTarget = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactEndTarget")]
            pub ContactEndTarget = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget;
        }
        methods {
            inst fn Dispose();
            inst fn get_BeginCallbackTargets() -> crate::System::ReadOnlySpan_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget>;
            inst fn get_EndCallbackTargets() -> crate::System::ReadOnlySpan_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactBeginTarget"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/ContactCallbackTargets/ContactBeginTarget", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactBeginTarget")]
    struct PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget {
        fields {
            pub m_BeginEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactBeginEvent,
        }
        methods {
            inst fn get_beginEvent() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactBeginEvent;
            inst fn get_shapeTargetA() -> __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback>;
            inst fn get_shapeTargetB() -> __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactEndTarget"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/ContactCallbackTargets/ContactEndTarget", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactEndTarget")]
    struct PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget {
        fields {
            pub m_EndEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactEndEvent,
        }
        methods {
            inst fn get_endEvent() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactEndEvent;
            inst fn get_shapeTargetA() -> __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback>;
            inst fn get_shapeTargetB() -> __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IBodyUpdateCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/IBodyUpdateCallback", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IBodyUpdateCallback")]
    interface PhysicsCallbacks_IBodyUpdateCallback, contract = PhysicsCallbacks_IBodyUpdateCallback_Methods {
        methods {
            virtual(0) fn OnBodyUpdate2D(bodyUpdateEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_BodyUpdateEvent);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/IContactCallback", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactCallback")]
    interface PhysicsCallbacks_IContactCallback, contract = PhysicsCallbacks_IContactCallback_Methods {
        methods {
            virtual(0) fn OnContactBegin2D(beginEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactBeginEvent);
            virtual(1) fn OnContactEnd2D(endEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactEndEvent);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactFilterCallback"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/IContactFilterCallback", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactFilterCallback")]
    interface PhysicsCallbacks_IContactFilterCallback, contract = PhysicsCallbacks_IContactFilterCallback_Methods {
        methods {
            virtual(0) fn OnContactFilter2D(contactFilterEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactFilterEvent) -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IJointThresholdCallback"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/IJointThresholdCallback", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IJointThresholdCallback")]
    interface PhysicsCallbacks_IJointThresholdCallback, contract = PhysicsCallbacks_IJointThresholdCallback_Methods {
        methods {
            virtual(0) fn OnJointThreshold2D(thresholdEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_JointThresholdEvent);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IPreSolveCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/IPreSolveCallback", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IPreSolveCallback")]
    interface PhysicsCallbacks_IPreSolveCallback, contract = PhysicsCallbacks_IPreSolveCallback_Methods {
        methods {
            virtual(0) fn OnPreSolve2D(preSolveEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_PreSolveEvent) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ITriggerCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/ITriggerCallback", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ITriggerCallback")]
    interface PhysicsCallbacks_ITriggerCallback, contract = PhysicsCallbacks_ITriggerCallback_Methods {
        methods {
            virtual(0) fn OnTriggerBegin2D(beginEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerBeginEvent);
            virtual(1) fn OnTriggerEnd2D(endEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerEndEvent);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/JointThresholdCallbackTargets", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets")]
    struct PhysicsCallbacks_JointThresholdCallbackTargets {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_JointThresholdCallbackTargets: crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets+JointThresholdTarget")]
            pub JointThresholdTarget = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget;
        }
        methods {
            inst fn Dispose();
            inst fn get_jointThresholdCallbackTargets() -> crate::System::ReadOnlySpan_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets+JointThresholdTarget"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/JointThresholdCallbackTargets/JointThresholdTarget", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets+JointThresholdTarget")]
    struct PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget {
        fields {
            pub m_JointThresholdEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_JointThresholdEvent,
        }
        methods {
            inst fn get_jointTarget() -> __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IJointThresholdCallback>;
            inst fn get_jointThresholdEvent() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_JointThresholdEvent;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/TriggerCallbackTargets", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets")]
    struct PhysicsCallbacks_TriggerCallbackTargets {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_BeginCallbackTargets: crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
            pub m_EndCallbackTargets: crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerBeginTarget")]
            pub TriggerBeginTarget = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerEndTarget")]
            pub TriggerEndTarget = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget;
        }
        methods {
            inst fn Dispose();
            inst fn get_BeginCallbackTargets() -> crate::System::ReadOnlySpan_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget>;
            inst fn get_EndCallbackTargets() -> crate::System::ReadOnlySpan_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerBeginTarget"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/TriggerCallbackTargets/TriggerBeginTarget", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerBeginTarget")]
    struct PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget {
        fields {
            pub m_BeginEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerBeginEvent,
        }
        methods {
            inst fn get_beginEvent() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerBeginEvent;
            inst fn get_triggerShapeTarget() -> __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback>;
            inst fn get_visitorShapeTarget() -> __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerEndTarget"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/TriggerCallbackTargets/TriggerEndTarget", feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerEndTarget")]
    struct PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget {
        fields {
            pub m_EndEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerEndEvent,
        }
        methods {
            inst fn get_endEvent() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerEndEvent;
            inst fn get_triggerShapeTarget() -> __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback>;
            inst fn get_visitorShapeTarget() -> __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback>;
        }
    }
}
