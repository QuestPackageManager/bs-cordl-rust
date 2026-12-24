use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeChildren")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeChildren", feature = "Unity+Hierarchy+HierarchyNodeChildren")]
    struct HierarchyNodeChildren {
        fields {
            pub m_Hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>,
            pub m_Ptr: __il::Gc<__il::Il2CppObject>,
            pub m_Version: i32,
            pub m_Count: i32,
        }
        types {
            #[cfg(feature = "Unity+Hierarchy+HierarchyNodeChildren+Enumerator")]
            pub Enumerator = crate::Unity::Hierarchy::HierarchyNodeChildren_Enumerator;
        }
        methods {
            inst fn GetEnumerator() -> crate::Unity::Hierarchy::HierarchyNodeChildren_Enumerator;
            inst fn ThrowIfVersionChanged();
            inst fn _ctor(hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>, nodeChildrenPtr: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeChildren+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeChildren/Enumerator", feature = "Unity+Hierarchy+HierarchyNodeChildren+Enumerator")]
    struct HierarchyNodeChildren_Enumerator {
        fields {
            pub m_Enumerable: crate::Unity::Hierarchy::HierarchyNodeChildren,
            pub m_Index: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn _ctor(enumerable: __il::ByRef<crate::Unity::Hierarchy::HierarchyNodeChildren>) = ".ctor";
            inst fn get_Current() -> crate::Unity::Hierarchy::HierarchyNode as __il::ByRefMut<crate::Unity::Hierarchy::HierarchyNode>;
        }
    }
}
