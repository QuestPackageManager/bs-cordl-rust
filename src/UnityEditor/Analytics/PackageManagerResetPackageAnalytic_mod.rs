use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+PackageManagerResetPackageAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "PackageManagerResetPackageAnalytic", feature = "UnityEditor+Analytics+PackageManagerResetPackageAnalytic")]
    class PackageManagerResetPackageAnalytic: crate::UnityEditor::Analytics::PackageManagerBaseAnalytic {
        methods {
            static fn CreatePackageManagerResetPackageAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::PackageManagerResetPackageAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
