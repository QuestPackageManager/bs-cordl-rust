use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+HtmlElementAttributesAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "HtmlElementAttributesAttribute", feature = "JetBrains+Annotations+HtmlElementAttributesAttribute")]
    class HtmlElementAttributesAttribute: crate::System::Attribute {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
