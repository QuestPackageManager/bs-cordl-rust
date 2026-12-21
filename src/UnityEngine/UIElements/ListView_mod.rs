use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ListView")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ListView", feature = "UnityEngine+UIElements+ListView")]
    class ListView: crate::UnityEngine::UIElements::BaseListView {
        fields {
            pub m_MakeItem: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_TemplateMakeItem: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_ItemTemplate: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
            pub m_BindItem: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>,
            pub m_UnbindItem: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>,
            pub m_DestroyItem: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+ListView+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::ListView_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+ListView+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::ListView_UxmlTraits;
        }
        methods {
            virtual(141) fn CreateViewController() -> __il::Gc<crate::UnityEngine::UIElements::CollectionViewController>;
            virtual(145) fn HasValidDataAndBindings() -> bool;
            ctor fn New();
            inst fn TemplateMakeItem() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn _ctor() = ".ctor";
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ListView+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ListView/UxmlFactory", feature = "UnityEngine+UIElements+ListView+UxmlFactory")]
    class ListView_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::ListView>, __il::Gc<crate::UnityEngine::UIElements::ListView_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ListView+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ListView/UxmlTraits", feature = "UnityEngine+UIElements+ListView+UxmlTraits")]
    class ListView_UxmlTraits: crate::UnityEngine::UIElements::BaseListView_UxmlTraits {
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
