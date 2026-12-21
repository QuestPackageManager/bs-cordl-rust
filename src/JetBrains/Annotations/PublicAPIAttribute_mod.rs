use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+PublicAPIAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "PublicAPIAttribute", feature = "JetBrains+Annotations+PublicAPIAttribute")]
    class PublicAPIAttribute: crate::System::Attribute {
        fields {
            pub _Comment_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(comment: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(comment: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Comment() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Comment(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
