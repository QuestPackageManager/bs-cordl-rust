use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+PackageManagerRemovePackageAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "PackageManagerRemovePackageAnalytic", feature = "UnityEditor+Analytics+PackageManagerRemovePackageAnalytic")]
    class PackageManagerRemovePackageAnalytic: crate::UnityEditor::Analytics::PackageManagerBaseAnalytic {
        methods {
            static fn CreatePackageManagerRemovePackageAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::PackageManagerRemovePackageAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
