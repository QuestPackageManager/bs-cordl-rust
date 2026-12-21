use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+PackageManagerAddPackageAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "PackageManagerAddPackageAnalytic", feature = "UnityEditor+Analytics+PackageManagerAddPackageAnalytic")]
    class PackageManagerAddPackageAnalytic: crate::UnityEditor::Analytics::PackageManagerBaseAnalytic {
        methods {
            static fn CreatePackageManagerAddPackageAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::PackageManagerAddPackageAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
