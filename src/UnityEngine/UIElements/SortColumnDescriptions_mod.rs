use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SortColumnDescriptions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SortColumnDescriptions", feature = "UnityEngine+UIElements+SortColumnDescriptions")]
    class SortColumnDescriptions: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_Descriptions: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>,
            pub changed: __il::Gc<crate::System::Action>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+SortColumnDescriptions+UxmlObjectFactory")]
            pub UxmlObjectFactory = crate::UnityEngine::UIElements::SortColumnDescriptions_UxmlObjectFactory;
            #[cfg(feature = "UnityEngine+UIElements+SortColumnDescriptions+UxmlObjectFactory_1")]
            pub UxmlObjectFactory_1<T> = crate::UnityEngine::UIElements::SortColumnDescriptions_UxmlObjectFactory_1<T>;
            #[cfg(feature = "UnityEngine+UIElements+SortColumnDescriptions+UxmlObjectTraits_1")]
            pub UxmlObjectTraits_1<T> = crate::UnityEngine::UIElements::SortColumnDescriptions_UxmlObjectTraits_1<T>;
        }
        methods {
            inst fn Add(item: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>);
            inst fn Clear();
            inst fn Contains(item: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>;
            inst fn Insert(index: i32, desc: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>);
            ctor fn New();
            inst fn OnDescriptionChanged(desc: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>);
            inst fn Remove(desc: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>) -> bool;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            inst fn add_changed(value: __il::Gc<crate::System::Action>);
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn remove_changed(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SortColumnDescriptions+UxmlObjectFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SortColumnDescriptions/UxmlObjectFactory", feature = "UnityEngine+UIElements+SortColumnDescriptions+UxmlObjectFactory")]
    class SortColumnDescriptions_UxmlObjectFactory: crate::UnityEngine::UIElements::SortColumnDescriptions_UxmlObjectFactory_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SortColumnDescriptions+UxmlObjectFactory_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SortColumnDescriptions/UxmlObjectFactory`1", feature = "UnityEngine+UIElements+SortColumnDescriptions+UxmlObjectFactory_1")]
    class SortColumnDescriptions_UxmlObjectFactory_1<T>: crate::UnityEngine::UIElements::UxmlObjectFactory_2<T, __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions_UxmlObjectTraits_1<T>>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SortColumnDescriptions+UxmlObjectTraits_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SortColumnDescriptions/UxmlObjectTraits`1", feature = "UnityEngine+UIElements+SortColumnDescriptions+UxmlObjectTraits_1")]
    class SortColumnDescriptions_UxmlObjectTraits_1<T>: crate::UnityEngine::UIElements::UxmlObjectTraits_1<T> {
        fields {
            pub m_SortColumnDescriptions: __il::Gc<crate::UnityEngine::UIElements::UxmlObjectListAttributeDescription_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>,
        }
        methods {
            virtual(4) fn Init(obj: __il::ByRefMut<T>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
