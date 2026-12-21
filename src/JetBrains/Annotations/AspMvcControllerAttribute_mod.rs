use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AspMvcControllerAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AspMvcControllerAttribute", feature = "JetBrains+Annotations+AspMvcControllerAttribute")]
    class AspMvcControllerAttribute: crate::System::Attribute {
        fields {
            pub _AnonymousProperty_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(anonymousProperty: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(anonymousProperty: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_AnonymousProperty() -> __il::Gc<__il::Il2CppString>;
            inst fn set_AnonymousProperty(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
