use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+DefaultHierarchySearchQueryParser")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "DefaultHierarchySearchQueryParser", feature = "Unity+Hierarchy+DefaultHierarchySearchQueryParser")]
    class DefaultHierarchySearchQueryParser: __il::Il2CppObject {
        implements {
            crate::Unity::Hierarchy::IHierarchySearchQueryParser,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
