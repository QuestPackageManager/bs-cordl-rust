use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+MacroAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "MacroAttribute", feature = "JetBrains+Annotations+MacroAttribute")]
    class MacroAttribute: crate::System::Attribute {
        fields {
            pub _Expression_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Editable_k__BackingField: i32,
            pub _Target_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Editable() -> i32;
            inst fn get_Expression() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Target() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Editable(value: i32);
            inst fn set_Expression(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Target(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
