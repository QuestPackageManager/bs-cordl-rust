use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DocumentationInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DocumentationInfo", feature = "UnityEngine+Rendering+DocumentationInfo")]
    class DocumentationInfo: __il::Il2CppObject {
        consts {
            fallbackVersion: &'static str = "13.1";
            packageDocumentationUrl: &'static str = "https://docs.unity3d.com/Packages/{0}@{1}/manual/";
            url: &'static str = "https://docs.unity3d.com/Packages/{0}@{1}/manual/{2}.html{3}";
        }
        methods {
            static fn GetDefaultPackageLink_Il2CppString0(packageName: __il::Gc<__il::Il2CppString>, packageVersion: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetDefaultPackageLink";
            static fn GetDefaultPackageLink_Il2CppString1(packageName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetDefaultPackageLink";
            static fn GetPackageLink_Il2CppString1(packageName: __il::Gc<__il::Il2CppString>, packageVersion: __il::Gc<__il::Il2CppString>, pageName: __il::Gc<__il::Il2CppString>, pageHash: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetPackageLink";
            static fn GetPackageLink_Il2CppString_Il2CppString_Il2CppString0(packageName: __il::Gc<__il::Il2CppString>, packageVersion: __il::Gc<__il::Il2CppString>, pageName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetPackageLink";
            static fn GetPageLink_Il2CppString1(packageName: __il::Gc<__il::Il2CppString>, pageName: __il::Gc<__il::Il2CppString>, pageHash: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetPageLink";
            static fn GetPageLink_Il2CppString_Il2CppString0(packageName: __il::Gc<__il::Il2CppString>, pageName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetPageLink";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_version() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
