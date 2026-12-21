use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyPropertyUnmanaged_1")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyPropertyUnmanaged`1", feature = "Unity+Hierarchy+HierarchyPropertyUnmanaged_1")]
    struct HierarchyPropertyUnmanaged_1<T> {
        implements {
            crate::System::IEquatable_1<crate::Unity::Hierarchy::HierarchyPropertyUnmanaged_1<T>>,
            crate::Unity::Hierarchy::IHierarchyProperty_1<T>,
        }
        fields {
            pub m_Hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>,
            pub m_Property: crate::Unity::Hierarchy::HierarchyPropertyId,
        }
        methods {
            inst fn Equals_HierarchyPropertyUnmanaged_1_0(other: crate::Unity::Hierarchy::HierarchyPropertyUnmanaged_1<T>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetValue(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> T;
            inst fn SetValue(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, value: T);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn Unity_Hierarchy_IHierarchyProperty_T__GetValue(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> T = "Unity.Hierarchy.IHierarchyProperty<T>.GetValue";
            inst fn Unity_Hierarchy_IHierarchyProperty_T__SetValue(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, value: T) = "Unity.Hierarchy.IHierarchyProperty<T>.SetValue";
            inst fn _ctor(hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>, property: __il::ByRef<crate::Unity::Hierarchy::HierarchyPropertyId>) = ".ctor";
        }
    }
}
