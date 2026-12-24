use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+IHierarchyProperty_1")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "IHierarchyProperty`1", feature = "Unity+Hierarchy+IHierarchyProperty_1")]
    interface IHierarchyProperty_1<T>, contract = IHierarchyProperty_1_Methods {
        methods {
            virtual(0) fn GetValue(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> T;
            virtual(1) fn SetValue(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, value: T);
        }
    }
}
