use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+GeometryChangedEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "GeometryChangedEvent", feature = "UnityEngine+UIElements+GeometryChangedEvent")]
    class GeometryChangedEvent: crate::UnityEngine::UIElements::EventBase_1<__il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>>, fields_at = 0x64 {
        fields {
            pub _oldRect_k__BackingField: crate::UnityEngine::Rect,
            pub _newRect_k__BackingField: crate::UnityEngine::Rect,
            pub _layoutPass_k__BackingField: i32,
        }
        methods {
            static fn GetPooled(oldRect: crate::UnityEngine::Rect, newRect: crate::UnityEngine::Rect) -> __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_layoutPass() -> i32;
            inst fn get_newRect() -> crate::UnityEngine::Rect;
            inst fn get_oldRect() -> crate::UnityEngine::Rect;
            inst fn set_layoutPass(value: i32);
            inst fn set_newRect(value: crate::UnityEngine::Rect);
            inst fn set_oldRect(value: crate::UnityEngine::Rect);
        }
    }
}
