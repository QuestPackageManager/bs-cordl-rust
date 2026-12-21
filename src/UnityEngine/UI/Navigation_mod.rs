use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Navigation")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Navigation", feature = "UnityEngine+UI+Navigation")]
    struct Navigation {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UI::Navigation>,
        }
        fields {
            pub m_Mode: crate::UnityEngine::UI::Navigation_Mode,
            pub m_WrapAround: bool,
            pub m_SelectOnUp: __il::Gc<crate::UnityEngine::UI::Selectable>,
            pub m_SelectOnDown: __il::Gc<crate::UnityEngine::UI::Selectable>,
            pub m_SelectOnLeft: __il::Gc<crate::UnityEngine::UI::Selectable>,
            pub m_SelectOnRight: __il::Gc<crate::UnityEngine::UI::Selectable>,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+Navigation+Mode")]
            pub Mode = crate::UnityEngine::UI::Navigation_Mode;
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::UI::Navigation) -> bool;
            static fn get_defaultNavigation() -> crate::UnityEngine::UI::Navigation;
            inst fn get_mode() -> crate::UnityEngine::UI::Navigation_Mode;
            inst fn get_selectOnDown() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            inst fn get_selectOnLeft() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            inst fn get_selectOnRight() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            inst fn get_selectOnUp() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            inst fn get_wrapAround() -> bool;
            inst fn set_mode(value: crate::UnityEngine::UI::Navigation_Mode);
            inst fn set_selectOnDown(value: __il::Gc<crate::UnityEngine::UI::Selectable>);
            inst fn set_selectOnLeft(value: __il::Gc<crate::UnityEngine::UI::Selectable>);
            inst fn set_selectOnRight(value: __il::Gc<crate::UnityEngine::UI::Selectable>);
            inst fn set_selectOnUp(value: __il::Gc<crate::UnityEngine::UI::Selectable>);
            inst fn set_wrapAround(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Navigation+Mode")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Navigation/Mode")]
    enum Navigation_Mode: i32 {
        Automatic = 3i32,
        Explicit = 4i32,
        Horizontal = 1i32,
        None = 0i32,
        Vertical = 2i32,
    }
}
