use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+PathReferenceAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "PathReferenceAttribute", feature = "JetBrains+Annotations+PathReferenceAttribute")]
    class PathReferenceAttribute: crate::System::Attribute {
        fields {
            pub _BasePath_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(basePath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(basePath: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_BasePath() -> __il::Gc<__il::Il2CppString>;
            inst fn set_BasePath(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
