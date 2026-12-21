use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TreeView")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TreeView", feature = "UnityEngine+UIElements+TreeView")]
    class TreeView: crate::UnityEngine::UIElements::BaseTreeView {
        fields {
            pub m_MakeItem: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_TemplateMakeItem: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_ItemTemplate: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
            pub m_BindItem: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>,
            pub m_UnbindItem: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>,
            pub m_DestroyItem: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TreeView+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::TreeView_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+TreeView+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::TreeView_UxmlTraits;
        }
        methods {
            virtual(141) fn CreateViewController() -> __il::Gc<crate::UnityEngine::UIElements::CollectionViewController>;
            virtual(145) fn HasValidDataAndBindings() -> bool;
            ctor fn New_0();
            ctor fn New_Func_1_Action_2_1(makeItem: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, bindItem: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>);
            inst fn TemplateMakeItem() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Func_1_Action_2_1(makeItem: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>, bindItem: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>) = ".ctor";
            inst fn get_bindItem() -> __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>;
            inst fn get_destroyItem() -> __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_itemTemplate() -> __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>;
            inst fn get_makeItem() -> __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_unbindItem() -> __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>;
            inst fn set_bindItem(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>);
            inst fn set_destroyItem(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn set_itemTemplate(value: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
            inst fn set_makeItem(value: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn set_unbindItem(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TreeView+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TreeView/UxmlFactory", feature = "UnityEngine+UIElements+TreeView+UxmlFactory")]
    class TreeView_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::TreeView>, __il::Gc<crate::UnityEngine::UIElements::TreeView_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TreeView+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TreeView/UxmlTraits", feature = "UnityEngine+UIElements+TreeView+UxmlTraits")]
    class TreeView_UxmlTraits: crate::UnityEngine::UIElements::BaseTreeView_UxmlTraits {
        fields {
            pub m_ItemTemplate: __il::Gc<crate::UnityEngine::UIElements::UxmlAssetAttributeDescription_1<__il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>>>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
