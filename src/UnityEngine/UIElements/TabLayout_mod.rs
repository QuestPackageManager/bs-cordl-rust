use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TabLayout")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TabLayout", feature = "UnityEngine+UIElements+TabLayout")]
    class TabLayout: __il::Il2CppObject {
        fields {
            pub m_TabView: __il::Gc<crate::UnityEngine::UIElements::TabView>,
            pub m_TabHeaders: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_IsVertical: bool,
        }
        methods {
            static fn GetHeight(t: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> f32;
            inst fn GetTabOffset(tab: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> f32;
            static fn GetWidth(t: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> f32;
            inst fn InitOrderTabs();
            ctor fn New(tabView: __il::Gc<crate::UnityEngine::UIElements::TabView>, isVertical: bool);
            inst fn ReorderDisplay(from: i32, to: i32);
            inst fn _ctor(tabView: __il::Gc<crate::UnityEngine::UIElements::TabView>, isVertical: bool) = ".ctor";
        }
    }
}
