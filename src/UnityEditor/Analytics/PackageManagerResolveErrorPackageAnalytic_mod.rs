use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+PackageManagerResolveErrorPackageAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "PackageManagerResolveErrorPackageAnalytic", feature = "UnityEditor+Analytics+PackageManagerResolveErrorPackageAnalytic")]
    class PackageManagerResolveErrorPackageAnalytic: crate::UnityEditor::Analytics::PackageManagerBaseAnalytic {
        fields {
            pub reason: __il::Gc<__il::Il2CppString>,
            pub action: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn CreatePackageManagerResolveErrorPackageAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::PackageManagerResolveErrorPackageAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
