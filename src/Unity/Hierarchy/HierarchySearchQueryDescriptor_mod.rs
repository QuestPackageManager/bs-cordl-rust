use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchySearchQueryDescriptor")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchySearchQueryDescriptor", feature = "Unity+Hierarchy+HierarchySearchQueryDescriptor")]
    class HierarchySearchQueryDescriptor: __il::Il2CppObject {
        fields {
            pub m_Query: __il::Gc<__il::Il2CppString>,
            pub _SystemFilters_k__BackingField: __il::Gc<__il::Il2CppArray<crate::Unity::Hierarchy::HierarchySearchFilter>>,
            pub _Filters_k__BackingField: __il::Gc<__il::Il2CppArray<crate::Unity::Hierarchy::HierarchySearchFilter>>,
            pub _TextValues_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _Strict_k__BackingField: bool,
            pub _Invalid_k__BackingField: bool,
        }
        methods {
            inst fn BuildFilterQuery() -> __il::Gc<__il::Il2CppString>;
            inst fn BuildQuery() -> __il::Gc<__il::Il2CppString>;
            inst fn BuildSystemFilterQuery() -> __il::Gc<__il::Il2CppString>;
            inst fn BuildTextQuery() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(filters: __il::Gc<__il::Il2CppArray<crate::Unity::Hierarchy::HierarchySearchFilter>>, textValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn Where<T>(src: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, pred: __il::Gc<crate::System::Func_2<T, bool>>) -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn _ctor(filters: __il::Gc<__il::Il2CppArray<crate::Unity::Hierarchy::HierarchySearchFilter>>, textValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_Filters() -> __il::Gc<__il::Il2CppArray<crate::Unity::Hierarchy::HierarchySearchFilter>>;
            inst fn get_Query() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SystemFilters() -> __il::Gc<__il::Il2CppArray<crate::Unity::Hierarchy::HierarchySearchFilter>>;
            inst fn get_TextValues() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn set_Filters(value: __il::Gc<__il::Il2CppArray<crate::Unity::Hierarchy::HierarchySearchFilter>>);
            inst fn set_Invalid(value: bool);
            inst fn set_Strict(value: bool);
            inst fn set_SystemFilters(value: __il::Gc<__il::Il2CppArray<crate::Unity::Hierarchy::HierarchySearchFilter>>);
            inst fn set_TextValues(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
