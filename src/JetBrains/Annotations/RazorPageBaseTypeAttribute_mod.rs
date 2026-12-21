use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+RazorPageBaseTypeAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "RazorPageBaseTypeAttribute", feature = "JetBrains+Annotations+RazorPageBaseTypeAttribute")]
    class RazorPageBaseTypeAttribute: crate::System::Attribute {
        fields {
            pub _BaseType_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _PageName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_Il2CppString0(baseType: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString1(baseType: __il::Gc<__il::Il2CppString>, pageName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppString0(baseType: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString1(baseType: __il::Gc<__il::Il2CppString>, pageName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_BaseType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PageName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_BaseType(value: __il::Gc<__il::Il2CppString>);
            inst fn set_PageName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
