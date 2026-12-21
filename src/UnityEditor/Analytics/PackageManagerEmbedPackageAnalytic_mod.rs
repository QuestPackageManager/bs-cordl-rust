use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+PackageManagerEmbedPackageAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "PackageManagerEmbedPackageAnalytic", feature = "UnityEditor+Analytics+PackageManagerEmbedPackageAnalytic")]
    class PackageManagerEmbedPackageAnalytic: crate::UnityEditor::Analytics::PackageManagerBaseAnalytic {
        methods {
            static fn CreatePackageManagerEmbedPackageAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::PackageManagerEmbedPackageAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
