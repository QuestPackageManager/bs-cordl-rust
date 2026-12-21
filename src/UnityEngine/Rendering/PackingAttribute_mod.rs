use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+PackingAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "PackingAttribute", feature = "UnityEngine+Rendering+PackingAttribute")]
    class PackingAttribute: crate::System::Attribute {
        fields {
            pub displayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub range: __il::Gc<__il::Il2CppArray<f32>>,
            pub packingScheme: crate::UnityEngine::Rendering::FieldPacking,
            pub offsetInSource: i32,
            pub sizeInBits: i32,
            pub isDirection: bool,
            pub sRGBDisplay: bool,
            pub checkIsNormalized: bool,
            pub preprocessor: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_Il2CppArray0(displayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, packingScheme: crate::UnityEngine::Rendering::FieldPacking, bitSize: i32, offsetInSource: i32, minValue: f32, maxValue: f32, isDirection: bool, sRGBDisplay: bool, checkIsNormalized: bool, preprocessor: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString1(displayName: __il::Gc<__il::Il2CppString>, packingScheme: crate::UnityEngine::Rendering::FieldPacking, bitSize: i32, offsetInSource: i32, minValue: f32, maxValue: f32, isDirection: bool, sRGBDisplay: bool, checkIsNormalized: bool, preprocessor: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppArray0(displayNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, packingScheme: crate::UnityEngine::Rendering::FieldPacking, bitSize: i32, offsetInSource: i32, minValue: f32, maxValue: f32, isDirection: bool, sRGBDisplay: bool, checkIsNormalized: bool, preprocessor: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString1(displayName: __il::Gc<__il::Il2CppString>, packingScheme: crate::UnityEngine::Rendering::FieldPacking, bitSize: i32, offsetInSource: i32, minValue: f32, maxValue: f32, isDirection: bool, sRGBDisplay: bool, checkIsNormalized: bool, preprocessor: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
