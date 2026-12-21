use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventCategoryAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventCategoryAttribute", feature = "UnityEngine+UIElements+EventCategoryAttribute")]
    class EventCategoryAttribute: crate::System::Attribute {
        fields {
            pub category: crate::UnityEngine::UIElements::EventCategory,
        }
        methods {
            ctor fn New(category: crate::UnityEngine::UIElements::EventCategory);
            inst fn _ctor(category: crate::UnityEngine::UIElements::EventCategory) = ".ctor";
        }
    }
}
