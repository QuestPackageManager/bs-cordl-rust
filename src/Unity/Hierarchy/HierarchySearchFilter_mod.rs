use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchySearchFilter")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchySearchFilter", feature = "Unity+Hierarchy+HierarchySearchFilter")]
    struct HierarchySearchFilter {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Value_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _NumValue_k__BackingField: f32,
            pub _Op_k__BackingField: crate::Unity::Hierarchy::HierarchySearchFilterOperator,
        }
        methods {
            static fn QuoteStringIfNeeded(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString_1() -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_HierarchySearchFilterOperator0(op: crate::Unity::Hierarchy::HierarchySearchFilterOperator) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn get_Invalid() -> crate::Unity::Hierarchy::HierarchySearchFilter as __il::ByRefMut<crate::Unity::Hierarchy::HierarchySearchFilter>;
            inst fn get_IsValid() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NumValue() -> f32;
            inst fn get_Op() -> crate::Unity::Hierarchy::HierarchySearchFilterOperator;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
