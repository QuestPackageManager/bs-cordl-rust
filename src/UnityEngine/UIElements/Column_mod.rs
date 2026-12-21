use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Column")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Column", feature = "UnityEngine+UIElements+Column")]
    class Column: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::INotifyBindablePropertyChanged,
        }
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Title: __il::Gc<__il::Il2CppString>,
            pub m_Icon: crate::UnityEngine::UIElements::Background,
            pub m_Visible: bool,
            pub m_Width: crate::UnityEngine::UIElements::Length,
            pub m_MinWidth: crate::UnityEngine::UIElements::Length,
            pub m_MaxWidth: crate::UnityEngine::UIElements::Length,
            pub m_DesiredWidth: f32,
            pub m_Stretchable: bool,
            pub m_Sortable: bool,
            pub m_Optional: bool,
            pub m_Resizable: bool,
            pub m_HeaderTemplate: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
            pub m_CellTemplate: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
            pub m_MakeHeader: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_BindHeader: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_UnbindHeader: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_DestroyHeader: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_MakeCell: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub m_BindCell: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>,
            pub m_UnbindCellItem: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>,
            pub propertyChanged: __il::Gc<crate::System::EventHandler_1<crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs>>,
            pub _comparison_k__BackingField: __il::Gc<crate::System::Comparison_1<i32>>,
            pub _bindingPath_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _destroyCell_k__BackingField: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub _collection_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Columns>,
            pub changed: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::Column>, crate::UnityEngine::UIElements::ColumnDataType>>,
            pub resized: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Column+UxmlObjectFactory")]
            pub UxmlObjectFactory = crate::UnityEngine::UIElements::Column_UxmlObjectFactory;
            #[cfg(feature = "UnityEngine+UIElements+Column+UxmlObjectFactory_1")]
            pub UxmlObjectFactory_1<T> = crate::UnityEngine::UIElements::Column_UxmlObjectFactory_1<T>;
            #[cfg(feature = "UnityEngine+UIElements+Column+UxmlObjectTraits_1")]
            pub UxmlObjectTraits_1<T> = crate::UnityEngine::UIElements::Column_UxmlObjectTraits_1<T>;
        }
        methods {
            inst fn GetMaxWidth(layoutWidth: f32) -> f32;
            inst fn GetMinWidth(layoutWidth: f32) -> f32;
            inst fn GetWidth(layoutWidth: f32) -> f32;
            ctor fn New();
            inst fn NotifyChange(_cordl_type: crate::UnityEngine::UIElements::ColumnDataType);
            inst fn NotifyPropertyChanged(property: __il::ByRef<crate::UnityEngine::UIElements::BindingId>);
            inst fn _ctor() = ".ctor";
            inst fn add_changed(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::Column>, crate::UnityEngine::UIElements::ColumnDataType>>);
            inst fn add_propertyChanged(value: __il::Gc<crate::System::EventHandler_1<crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs>>);
            inst fn add_resized(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>);
            inst fn get_bindCell() -> __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>;
            inst fn get_bindHeader() -> __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_cellTemplate() -> __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>;
            inst fn get_collection() -> __il::Gc<crate::UnityEngine::UIElements::Columns>;
            inst fn get_comparison() -> __il::Gc<crate::System::Comparison_1<i32>>;
            inst fn get_desiredWidth() -> f32;
            inst fn get_destroyCell() -> __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_destroyHeader() -> __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_displayIndex() -> i32;
            inst fn get_headerTemplate() -> __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>;
            inst fn get_icon() -> crate::UnityEngine::UIElements::Background;
            inst fn get_index() -> i32;
            inst fn get_makeCell() -> __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_makeHeader() -> __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_maxWidth() -> crate::UnityEngine::UIElements::Length;
            inst fn get_minWidth() -> crate::UnityEngine::UIElements::Length;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_optional() -> bool;
            inst fn get_resizable() -> bool;
            inst fn get_sortable() -> bool;
            inst fn get_stretchable() -> bool;
            inst fn get_title() -> __il::Gc<__il::Il2CppString>;
            inst fn get_unbindCell() -> __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, i32>>;
            inst fn get_unbindHeader() -> __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>;
            inst fn get_visible() -> bool;
            inst fn get_visibleIndex() -> i32;
            inst fn get_width() -> crate::UnityEngine::UIElements::Length;
            inst fn remove_changed(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::Column>, crate::UnityEngine::UIElements::ColumnDataType>>);
            inst fn remove_propertyChanged(value: __il::Gc<crate::System::EventHandler_1<crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs>>);
            inst fn remove_resized(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>);
            inst fn set_bindingPath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_cellTemplate(value: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
            inst fn set_collection(value: __il::Gc<crate::UnityEngine::UIElements::Columns>);
            inst fn set_desiredWidth(value: f32);
            inst fn set_headerTemplate(value: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
            inst fn set_icon(value: crate::UnityEngine::UIElements::Background);
            inst fn set_makeCell(value: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn set_makeHeader(value: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>);
            inst fn set_maxWidth(value: crate::UnityEngine::UIElements::Length);
            inst fn set_minWidth(value: crate::UnityEngine::UIElements::Length);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_optional(value: bool);
            inst fn set_resizable(value: bool);
            inst fn set_sortable(value: bool);
            inst fn set_stretchable(value: bool);
            inst fn set_title(value: __il::Gc<__il::Il2CppString>);
            inst fn set_visible(value: bool);
            inst fn set_width(value: crate::UnityEngine::UIElements::Length);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Column+UxmlObjectFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Column/UxmlObjectFactory", feature = "UnityEngine+UIElements+Column+UxmlObjectFactory")]
    class Column_UxmlObjectFactory: crate::UnityEngine::UIElements::Column_UxmlObjectFactory_1<__il::Gc<crate::UnityEngine::UIElements::Column>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Column+UxmlObjectFactory_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Column/UxmlObjectFactory`1", feature = "UnityEngine+UIElements+Column+UxmlObjectFactory_1")]
    class Column_UxmlObjectFactory_1<T>: crate::UnityEngine::UIElements::UxmlObjectFactory_2<T, __il::Gc<crate::UnityEngine::UIElements::Column_UxmlObjectTraits_1<T>>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Column+UxmlObjectTraits_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Column/UxmlObjectTraits`1", feature = "UnityEngine+UIElements+Column+UxmlObjectTraits_1")]
    class Column_UxmlObjectTraits_1<T>: crate::UnityEngine::UIElements::UxmlObjectTraits_1<T> {
        fields {
            pub m_Name: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_Text: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_Visible: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_Width: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_MinWidth: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_MaxWidth: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_Stretch: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_Sortable: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_Optional: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_Resizable: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_HeaderTemplateId: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_CellTemplateId: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_BindingPath: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(obj: __il::ByRefMut<T>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            static fn ParseLength(str: __il::Gc<__il::Il2CppString>, defaultValue: crate::UnityEngine::UIElements::Length) -> crate::UnityEngine::UIElements::Length;
            inst fn _ctor() = ".ctor";
        }
    }
}
