use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+NativeTypeAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "NativeTypeAttribute", feature = "UnityEngine+Bindings+NativeTypeAttribute")]
    class NativeTypeAttribute: crate::System::Attribute {
        fields {
            pub _Header_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IntermediateScriptingStructName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _CodegenOptions_k__BackingField: crate::UnityEngine::Bindings::CodegenOptions,
        }
        methods {
            ctor fn New_0();
            ctor fn New_CodegenOptions1(codegenOptions: crate::UnityEngine::Bindings::CodegenOptions);
            ctor fn New_CodegenOptions_Il2CppString3(codegenOptions: crate::UnityEngine::Bindings::CodegenOptions, intermediateStructName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString2(header: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_CodegenOptions1(codegenOptions: crate::UnityEngine::Bindings::CodegenOptions) = ".ctor";
            inst fn _ctor_CodegenOptions_Il2CppString3(codegenOptions: crate::UnityEngine::Bindings::CodegenOptions, intermediateStructName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString2(header: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn set_CodegenOptions(value: crate::UnityEngine::Bindings::CodegenOptions);
            inst fn set_Header(value: __il::Gc<__il::Il2CppString>);
            inst fn set_IntermediateScriptingStructName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
