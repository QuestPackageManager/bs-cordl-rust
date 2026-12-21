use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+NativeClassAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "NativeClassAttribute", feature = "UnityEngine+NativeClassAttribute")]
    class NativeClassAttribute: crate::System::Attribute {
        fields {
            pub _QualifiedNativeName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Declaration_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_Il2CppString0(qualifiedCppName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString1(qualifiedCppName: __il::Gc<__il::Il2CppString>, declaration: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppString0(qualifiedCppName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString1(qualifiedCppName: __il::Gc<__il::Il2CppString>, declaration: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn set_Declaration(value: __il::Gc<__il::Il2CppString>);
            inst fn set_QualifiedNativeName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
