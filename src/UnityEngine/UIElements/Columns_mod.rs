use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Columns")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Columns", feature = "UnityEngine+UIElements+Columns")]
    class Columns: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::UnityEngine::UIElements::Column>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::Column>>,
            crate::System::Collections::IEnumerable,
            crate::UnityEngine::UIElements::INotifyBindablePropertyChanged,
        }
        fields {
            pub m_Columns: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub m_DisplayColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub m_VisibleColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub m_VisibleColumnsDirty: bool,
            pub m_StretchMode: crate::UnityEngine::UIElements::Columns_StretchMode,
            pub m_Reorderable: bool,
            pub m_Resizable: bool,
            pub m_ResizePreview: bool,
            pub m_PrimaryColumnName: __il::Gc<__il::Il2CppString>,
            pub propertyChanged: __il::Gc<crate::System::EventHandler_1<crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs>>,
            pub changed: __il::Gc<crate::System::Action_1<crate::UnityEngine::UIElements::ColumnsDataType>>,
            pub columnAdded: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::Column>, i32>>,
            pub columnRemoved: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub columnChanged: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::Column>, crate::UnityEngine::UIElements::ColumnDataType>>,
            pub columnResized: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub columnReordered: __il::Gc<crate::System::Action_3<__il::Gc<crate::UnityEngine::UIElements::Column>, i32, i32>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Columns+StretchMode")]
            pub StretchMode = crate::UnityEngine::UIElements::Columns_StretchMode;
            #[cfg(feature = "UnityEngine+UIElements+Columns+UxmlObjectFactory")]
            pub UxmlObjectFactory = crate::UnityEngine::UIElements::Columns_UxmlObjectFactory;
            #[cfg(feature = "UnityEngine+UIElements+Columns+UxmlObjectFactory_1")]
            pub UxmlObjectFactory_1<T> = crate::UnityEngine::UIElements::Columns_UxmlObjectFactory_1<T>;
            #[cfg(feature = "UnityEngine+UIElements+Columns+UxmlObjectTraits_1")]
            pub UxmlObjectTraits_1<T> = crate::UnityEngine::UIElements::Columns_UxmlObjectTraits_1<T>;
        }
        methods {
            inst fn Add(item: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn Clear();
            inst fn Contains_Column0(item: __il::Gc<crate::UnityEngine::UIElements::Column>) -> bool = "Contains";
            inst fn Contains_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> bool = "Contains";
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::Column>>>, arrayIndex: i32);
            inst fn DirtyVisibleColumns();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>;
            inst fn IndexOf(column: __il::Gc<crate::UnityEngine::UIElements::Column>) -> i32;
            inst fn InitOrderColumns();
            inst fn Insert(index: i32, column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn IsPrimary(column: __il::Gc<crate::UnityEngine::UIElements::Column>) -> bool;
            ctor fn New();
            inst fn NotifyChange(_cordl_type: crate::UnityEngine::UIElements::ColumnsDataType);
            inst fn NotifyPropertyChanged(property: __il::ByRef<crate::UnityEngine::UIElements::BindingId>);
            inst fn OnColumnChanged(column: __il::Gc<crate::UnityEngine::UIElements::Column>, _cordl_type: crate::UnityEngine::UIElements::ColumnDataType);
            inst fn OnColumnResized(column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn OnColumnsPropertyChanged(sender: __il::Gc<__il::Il2CppObject>, args: crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs);
            inst fn Remove(column: __il::Gc<crate::UnityEngine::UIElements::Column>) -> bool;
            inst fn ReorderDisplay(from: i32, to: i32);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn UpdateVisibleColumns();
            inst fn _ctor() = ".ctor";
            inst fn add_changed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::UIElements::ColumnsDataType>>);
            inst fn add_columnAdded(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::Column>, i32>>);
            inst fn add_columnChanged(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::Column>, crate::UnityEngine::UIElements::ColumnDataType>>);
            inst fn add_columnRemoved(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>);
            inst fn add_columnReordered(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::UnityEngine::UIElements::Column>, i32, i32>>);
            inst fn add_columnResized(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>);
            inst fn add_propertyChanged(value: __il::Gc<crate::System::EventHandler_1<crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs>>);
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Item_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::Column> = "get_Item";
            inst fn get_Item_i32_0(index: i32) -> __il::Gc<crate::UnityEngine::UIElements::Column> = "get_Item";
            inst fn get_displayList() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>;
            inst fn get_primaryColumnName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_reorderable() -> bool;
            inst fn get_resizable() -> bool;
            inst fn get_resizePreview() -> bool;
            inst fn get_stretchMode() -> crate::UnityEngine::UIElements::Columns_StretchMode;
            inst fn get_visibleList() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>;
            inst fn remove_changed(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::UIElements::ColumnsDataType>>);
            inst fn remove_columnAdded(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::Column>, i32>>);
            inst fn remove_columnChanged(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::Column>, crate::UnityEngine::UIElements::ColumnDataType>>);
            inst fn remove_columnRemoved(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>);
            inst fn remove_columnReordered(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::UnityEngine::UIElements::Column>, i32, i32>>);
            inst fn remove_columnResized(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>);
            inst fn remove_propertyChanged(value: __il::Gc<crate::System::EventHandler_1<crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs>>);
            inst fn set_primaryColumnName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_reorderable(value: bool);
            inst fn set_resizable(value: bool);
            inst fn set_resizePreview(value: bool);
            inst fn set_stretchMode(value: crate::UnityEngine::UIElements::Columns_StretchMode);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Columns+StretchMode")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Columns/StretchMode")]
    enum Columns_StretchMode: i32 {
        Grow = 0i32,
        GrowAndFill = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Columns+UxmlObjectFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Columns/UxmlObjectFactory", feature = "UnityEngine+UIElements+Columns+UxmlObjectFactory")]
    class Columns_UxmlObjectFactory: crate::UnityEngine::UIElements::Columns_UxmlObjectFactory_1<__il::Gc<crate::UnityEngine::UIElements::Columns>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Columns+UxmlObjectFactory_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Columns/UxmlObjectFactory`1", feature = "UnityEngine+UIElements+Columns+UxmlObjectFactory_1")]
    class Columns_UxmlObjectFactory_1<T>: crate::UnityEngine::UIElements::UxmlObjectFactory_2<T, __il::Gc<crate::UnityEngine::UIElements::Columns_UxmlObjectTraits_1<T>>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Columns+UxmlObjectTraits_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Columns/UxmlObjectTraits`1", feature = "UnityEngine+UIElements+Columns+UxmlObjectTraits_1")]
    class Columns_UxmlObjectTraits_1<T>: crate::UnityEngine::UIElements::UxmlObjectTraits_1<T> {
        fields {
            pub m_PrimaryColumnName: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_StretchMode: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::Columns_StretchMode>>,
            pub m_Reorderable: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_Resizable: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_ResizePreview: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_Columns: __il::Gc<crate::UnityEngine::UIElements::UxmlObjectListAttributeDescription_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
        }
        methods {
            virtual(4) fn Init(obj: __il::ByRefMut<T>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
