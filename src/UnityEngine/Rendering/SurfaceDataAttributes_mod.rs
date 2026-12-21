use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SurfaceDataAttributes")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SurfaceDataAttributes", feature = "UnityEngine+Rendering+SurfaceDataAttributes")]
    class SurfaceDataAttributes: crate::System::Attribute {
        fields {
            pub displayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub isDirection: bool,
            pub sRGBDisplay: bool,
            pub precision: crate::UnityEngine::Rendering::FieldPrecision,
            pub checkIsNormalized: bool,
            pub preprocessor: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_Il2CppArray1(displayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, isDirection: bool, sRGBDisplay: bool, precision: crate::UnityEngine::Rendering::FieldPrecision, checkIsNormalized: bool, preprocessor: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString0(displayName: __il::Gc<__il::Il2CppString>, isDirection: bool, sRGBDisplay: bool, precision: crate::UnityEngine::Rendering::FieldPrecision, checkIsNormalized: bool, preprocessor: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppArray1(displayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, isDirection: bool, sRGBDisplay: bool, precision: crate::UnityEngine::Rendering::FieldPrecision, checkIsNormalized: bool, preprocessor: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString0(displayName: __il::Gc<__il::Il2CppString>, isDirection: bool, sRGBDisplay: bool, precision: crate::UnityEngine::Rendering::FieldPrecision, checkIsNormalized: bool, preprocessor: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
