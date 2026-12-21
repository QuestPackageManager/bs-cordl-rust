use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SortColumnDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SortColumnDescription", feature = "UnityEngine+UIElements+SortColumnDescription")]
    class SortColumnDescription: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::INotifyBindablePropertyChanged,
        }
        fields {
            pub m_ColumnIndex: i32,
            pub m_ColumnName: __il::Gc<__il::Il2CppString>,
            pub m_SortDirection: crate::UnityEngine::UIElements::SortDirection,
            pub propertyChanged: __il::Gc<crate::System::EventHandler_1<crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs>>,
            pub _column_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Column>,
            pub changed: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+SortColumnDescription+UxmlObjectFactory")]
            pub UxmlObjectFactory = crate::UnityEngine::UIElements::SortColumnDescription_UxmlObjectFactory;
            #[cfg(feature = "UnityEngine+UIElements+SortColumnDescription+UxmlObjectFactory_1")]
            pub UxmlObjectFactory_1<T> = crate::UnityEngine::UIElements::SortColumnDescription_UxmlObjectFactory_1<T>;
            #[cfg(feature = "UnityEngine+UIElements+SortColumnDescription+UxmlObjectTraits_1")]
            pub UxmlObjectTraits_1<T> = crate::UnityEngine::UIElements::SortColumnDescription_UxmlObjectTraits_1<T>;
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString_SortDirection2(columnName: __il::Gc<__il::Il2CppString>, direction: crate::UnityEngine::UIElements::SortDirection);
            ctor fn New_i32_SortDirection1(columnIndex: i32, direction: crate::UnityEngine::UIElements::SortDirection);
            inst fn NotifyPropertyChanged(property: __il::ByRef<crate::UnityEngine::UIElements::BindingId>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_SortDirection2(columnName: __il::Gc<__il::Il2CppString>, direction: crate::UnityEngine::UIElements::SortDirection) = ".ctor";
            inst fn _ctor_i32_SortDirection1(columnIndex: i32, direction: crate::UnityEngine::UIElements::SortDirection) = ".ctor";
            inst fn add_changed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>);
            inst fn add_propertyChanged(value: __il::Gc<crate::System::EventHandler_1<crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs>>);
            inst fn get_column() -> __il::Gc<crate::UnityEngine::UIElements::Column>;
            inst fn get_columnIndex() -> i32;
            inst fn get_columnName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_direction() -> crate::UnityEngine::UIElements::SortDirection;
            inst fn remove_changed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>);
            inst fn remove_propertyChanged(value: __il::Gc<crate::System::EventHandler_1<crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs>>);
            inst fn set_column(value: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn set_columnIndex(value: i32);
            inst fn set_columnName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_direction(value: crate::UnityEngine::UIElements::SortDirection);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SortColumnDescription+UxmlObjectFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SortColumnDescription/UxmlObjectFactory", feature = "UnityEngine+UIElements+SortColumnDescription+UxmlObjectFactory")]
    class SortColumnDescription_UxmlObjectFactory: crate::UnityEngine::UIElements::SortColumnDescription_UxmlObjectFactory_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SortColumnDescription+UxmlObjectFactory_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SortColumnDescription/UxmlObjectFactory`1", feature = "UnityEngine+UIElements+SortColumnDescription+UxmlObjectFactory_1")]
    class SortColumnDescription_UxmlObjectFactory_1<T>: crate::UnityEngine::UIElements::UxmlObjectFactory_2<T, __il::Gc<crate::UnityEngine::UIElements::SortColumnDescription_UxmlObjectTraits_1<T>>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SortColumnDescription+UxmlObjectTraits_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SortColumnDescription/UxmlObjectTraits`1", feature = "UnityEngine+UIElements+SortColumnDescription+UxmlObjectTraits_1")]
    class SortColumnDescription_UxmlObjectTraits_1<T>: crate::UnityEngine::UIElements::UxmlObjectTraits_1<T> {
        fields {
            pub m_ColumnName: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_ColumnIndex: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_SortDescription: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::SortDirection>>,
        }
        methods {
            virtual(4) fn Init(obj: __il::ByRefMut<T>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
