use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+PackageManagerResolvePackageAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "PackageManagerResolvePackageAnalytic", feature = "UnityEditor+Analytics+PackageManagerResolvePackageAnalytic")]
    class PackageManagerResolvePackageAnalytic: crate::UnityEditor::Analytics::PackageManagerBaseAnalytic {
        fields {
            pub packages: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub package_registries: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub package_signatures: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub package_sources: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub package_types: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub package_compliance_statuses: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub package_signature_errorCodes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub package_publishing_channels: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            static fn CreatePackageManagerResolvePackageAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::PackageManagerResolvePackageAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
