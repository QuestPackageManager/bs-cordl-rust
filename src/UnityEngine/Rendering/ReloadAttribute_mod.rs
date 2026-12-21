use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ReloadAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ReloadAttribute", feature = "UnityEngine+Rendering+ReloadAttribute")]
    class ReloadAttribute: crate::System::Attribute {
        types {
            #[cfg(feature = "UnityEngine+Rendering+ReloadAttribute+Package")]
            pub Package = crate::UnityEngine::Rendering::ReloadAttribute_Package;
        }
        methods {
            ctor fn New_Il2CppArray_ReloadAttribute_Package0(paths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, package: crate::UnityEngine::Rendering::ReloadAttribute_Package);
            ctor fn New_Il2CppString_ReloadAttribute_Package1(path: __il::Gc<__il::Il2CppString>, package: crate::UnityEngine::Rendering::ReloadAttribute_Package);
            ctor fn New_Il2CppString_i32_i32_ReloadAttribute_Package2(pathFormat: __il::Gc<__il::Il2CppString>, rangeMin: i32, rangeMax: i32, package: crate::UnityEngine::Rendering::ReloadAttribute_Package);
            inst fn _ctor_Il2CppArray_ReloadAttribute_Package0(paths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, package: crate::UnityEngine::Rendering::ReloadAttribute_Package) = ".ctor";
            inst fn _ctor_Il2CppString_ReloadAttribute_Package1(path: __il::Gc<__il::Il2CppString>, package: crate::UnityEngine::Rendering::ReloadAttribute_Package) = ".ctor";
            inst fn _ctor_Il2CppString_i32_i32_ReloadAttribute_Package2(pathFormat: __il::Gc<__il::Il2CppString>, rangeMin: i32, rangeMax: i32, package: crate::UnityEngine::Rendering::ReloadAttribute_Package) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ReloadAttribute+Package")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ReloadAttribute/Package")]
    enum ReloadAttribute_Package: i32 {
        Builtin = 0i32,
        BuiltinExtra = 2i32,
        Root = 1i32,
    }
}
