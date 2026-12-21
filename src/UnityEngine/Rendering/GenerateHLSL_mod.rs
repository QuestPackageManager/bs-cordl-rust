use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GenerateHLSL")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GenerateHLSL", feature = "UnityEngine+Rendering+GenerateHLSL")]
    class GenerateHLSL: crate::System::Attribute {
        fields {
            pub packingRules: crate::UnityEngine::Rendering::PackingRules,
            pub containsPackedFields: bool,
            pub needAccessors: bool,
            pub needSetters: bool,
            pub needParamDebug: bool,
            pub paramDefinesStart: i32,
            pub omitStructDeclaration: bool,
            pub generateCBuffer: bool,
            pub constantRegister: i32,
            pub sourcePath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(rules: crate::UnityEngine::Rendering::PackingRules, needAccessors: bool, needSetters: bool, needParamDebug: bool, paramDefinesStart: i32, omitStructDeclaration: bool, containsPackedFields: bool, generateCBuffer: bool, constantRegister: i32, sourcePath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(rules: crate::UnityEngine::Rendering::PackingRules, needAccessors: bool, needSetters: bool, needParamDebug: bool, paramDefinesStart: i32, omitStructDeclaration: bool, containsPackedFields: bool, generateCBuffer: bool, constantRegister: i32, sourcePath: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
