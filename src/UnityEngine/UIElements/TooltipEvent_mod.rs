use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TooltipEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TooltipEvent", feature = "UnityEngine+UIElements+TooltipEvent")]
    class TooltipEvent: crate::UnityEngine::UIElements::EventBase_1<__il::Gc<crate::UnityEngine::UIElements::TooltipEvent>> {
        fields {
            pub _tooltip_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _rect_k__BackingField: crate::UnityEngine::Rect,
        }
        methods {
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_rect() -> crate::UnityEngine::Rect;
            inst fn set_rect(value: crate::UnityEngine::Rect);
            inst fn set_tooltip(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
