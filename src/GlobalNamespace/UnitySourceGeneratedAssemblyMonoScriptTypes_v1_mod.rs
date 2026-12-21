use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnitySourceGeneratedAssemblyMonoScriptTypes_v1")]
cordl_type! {
    #[il2cpp("", "UnitySourceGeneratedAssemblyMonoScriptTypes_v1", feature = "UnitySourceGeneratedAssemblyMonoScriptTypes_v1")]
    class UnitySourceGeneratedAssemblyMonoScriptTypes_v1: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnitySourceGeneratedAssemblyMonoScriptTypes_v1+MonoScriptData")]
            pub MonoScriptData = crate::GlobalNamespace::UnitySourceGeneratedAssemblyMonoScriptTypes_v1_MonoScriptData;
        }
        methods {
            static fn Get() -> crate::GlobalNamespace::UnitySourceGeneratedAssemblyMonoScriptTypes_v1_MonoScriptData;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnitySourceGeneratedAssemblyMonoScriptTypes_v1+MonoScriptData")]
cordl_type! {
    #[il2cpp("", "UnitySourceGeneratedAssemblyMonoScriptTypes_v1/MonoScriptData", feature = "UnitySourceGeneratedAssemblyMonoScriptTypes_v1+MonoScriptData")]
    struct UnitySourceGeneratedAssemblyMonoScriptTypes_v1_MonoScriptData {
        fields {
            pub FilePathsData: __il::Gc<__il::Il2CppArray<u8>>,
            pub TypesData: __il::Gc<__il::Il2CppArray<u8>>,
            pub TotalTypes: i32,
            pub TotalFiles: i32,
            pub IsEditorOnly: bool,
        }
    }
}
