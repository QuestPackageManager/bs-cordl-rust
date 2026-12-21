use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventInterestAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventInterestAttribute", feature = "UnityEngine+UIElements+EventInterestAttribute")]
    class EventInterestAttribute: crate::System::Attribute {
        fields {
            pub eventTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub categoryFlags: crate::UnityEngine::UIElements::EventCategoryFlags,
        }
        methods {
            ctor fn New_EventInterestOptions1(interests: crate::UnityEngine::UIElements::EventInterestOptions);
            ctor fn New_EventInterestOptionsInternal2(interests: crate::UnityEngine::UIElements::EventInterestOptionsInternal);
            ctor fn New_Il2CppArray0(eventTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            inst fn _ctor_EventInterestOptions1(interests: crate::UnityEngine::UIElements::EventInterestOptions) = ".ctor";
            inst fn _ctor_EventInterestOptionsInternal2(interests: crate::UnityEngine::UIElements::EventInterestOptionsInternal) = ".ctor";
            inst fn _ctor_Il2CppArray0(eventTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = ".ctor";
        }
    }
}
