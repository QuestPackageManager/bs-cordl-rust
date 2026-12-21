use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+PackageManagerTestAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "PackageManagerTestAnalytic", feature = "UnityEditor+Analytics+PackageManagerTestAnalytic")]
    class PackageManagerTestAnalytic: crate::UnityEditor::Analytics::PackageManagerBaseAnalytic {
        methods {
            static fn CreatePackageManagerTestAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::PackageManagerTestAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
