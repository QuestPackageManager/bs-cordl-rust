use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventInterestReflectionUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventInterestReflectionUtils", feature = "UnityEngine+UIElements+EventInterestReflectionUtils")]
    class EventInterestReflectionUtils: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+EventInterestReflectionUtils+DefaultEventInterests")]
            pub DefaultEventInterests = crate::UnityEngine::UIElements::EventInterestReflectionUtils_DefaultEventInterests;
        }
        methods {
            static fn ComputeDefaultEventInterests(elementType: __il::Gc<crate::System::Type>, methodName: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetDefaultEventInterests(elementType: __il::Gc<crate::System::Type>, defaultActionCategories: __il::ByRefMut<i32>, defaultActionAtTargetCategories: __il::ByRefMut<i32>, handleEventTrickleDownCategories: __il::ByRefMut<i32>, handleEventBubbleUpCategories: __il::ByRefMut<i32>);
            static fn GetEventCategory(eventType: __il::Gc<crate::System::Type>) -> crate::UnityEngine::UIElements::EventCategory;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+EventInterestReflectionUtils+DefaultEventInterests"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventInterestReflectionUtils/DefaultEventInterests", feature = "UnityEngine+UIElements+EventInterestReflectionUtils+DefaultEventInterests")]
    struct EventInterestReflectionUtils_DefaultEventInterests {
        fields {
            pub DefaultActionCategories: i32,
            pub DefaultActionAtTargetCategories: i32,
            pub HandleEventTrickleDownCategories: i32,
            pub HandleEventBubbleUpCategories: i32,
        }
    }
}
