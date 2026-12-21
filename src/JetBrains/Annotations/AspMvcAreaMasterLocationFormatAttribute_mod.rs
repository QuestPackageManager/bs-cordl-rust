use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AspMvcAreaMasterLocationFormatAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AspMvcAreaMasterLocationFormatAttribute", feature = "JetBrains+Annotations+AspMvcAreaMasterLocationFormatAttribute")]
    class AspMvcAreaMasterLocationFormatAttribute: crate::System::Attribute {
        fields {
            pub _Format_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(format: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(format: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Format() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Format(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
