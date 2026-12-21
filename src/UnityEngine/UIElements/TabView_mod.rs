use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TabView")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TabView", feature = "UnityEngine+UIElements+TabView")]
    class TabView: crate::UnityEngine::UIElements::VisualElement {
        fields {
            pub m_HeaderContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_ContentContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Tabs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Tab>>>,
            pub m_TabHeaders: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_ActiveTab: __il::Gc<crate::UnityEngine::UIElements::Tab>,
            pub m_ViewState: __il::Gc<crate::UnityEngine::UIElements::TabView_ViewState>,
            pub m_ApplyingViewState: bool,
            pub m_Reordering: bool,
            pub activeTabChanged: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::Tab>, __il::Gc<crate::UnityEngine::UIElements::Tab>>>,
            pub tabReordered: __il::Gc<crate::System::Action_2<i32, i32>>,
            pub tabClosed: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::Tab>, i32>>,
            pub m_Reorderable: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TabView+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::TabView_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+TabView+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::TabView_UxmlTraits;
            #[cfg(feature = "UnityEngine+UIElements+TabView+ViewState")]
            pub ViewState = crate::UnityEngine::UIElements::TabView_ViewState;
        }
        methods {
            inst fn FindTabByKey(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::Tab>;
            ctor fn New();
            inst fn OnElementAdded(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, index: i32);
            inst fn OnElementRemoved(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn OnTabClosed(tab: __il::Gc<crate::UnityEngine::UIElements::Tab>, index: i32);
            inst fn OnTabSelected(tab: __il::Gc<crate::UnityEngine::UIElements::Tab>);
            virtual(132) fn OnViewDataReady();
            inst fn ReorderTab(from: i32, to: i32);
            inst fn SaveViewState();
            inst fn _ctor() = ".ctor";
            inst fn get_activeTab() -> __il::Gc<crate::UnityEngine::UIElements::Tab>;
            virtual(135) fn get_contentContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_header() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_reorderable() -> bool;
            inst fn get_tabHeaders() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_tabs() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Tab>>>;
            inst fn set_activeTab(value: __il::Gc<crate::UnityEngine::UIElements::Tab>);
            inst fn set_reorderable(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TabView+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TabView/UxmlFactory", feature = "UnityEngine+UIElements+TabView+UxmlFactory")]
    class TabView_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::TabView>, __il::Gc<crate::UnityEngine::UIElements::TabView_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TabView+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TabView/UxmlTraits", feature = "UnityEngine+UIElements+TabView+UxmlTraits")]
    class TabView_UxmlTraits: crate::UnityEngine::UIElements::VisualElement_UxmlTraits {
        fields {
            pub m_Reorderable: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TabView+ViewState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TabView/ViewState", feature = "UnityEngine+UIElements+TabView+ViewState")]
    class TabView_ViewState: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_HasPersistedData: bool,
            pub m_TabOrder: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_ActiveTabKey: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Apply(tabView: __il::Gc<crate::UnityEngine::UIElements::TabView>);
            ctor fn New();
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            inst fn Save(tabView: __il::Gc<crate::UnityEngine::UIElements::TabView>);
            inst fn _ctor() = ".ctor";
        }
    }
}
