use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+PackageManagerStartServerPackageAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "PackageManagerStartServerPackageAnalytic", feature = "UnityEditor+Analytics+PackageManagerStartServerPackageAnalytic")]
    class PackageManagerStartServerPackageAnalytic: crate::UnityEditor::Analytics::PackageManagerBaseAnalytic {
        methods {
            static fn CreatePackageManagerStartServerPackageAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::PackageManagerStartServerPackageAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
