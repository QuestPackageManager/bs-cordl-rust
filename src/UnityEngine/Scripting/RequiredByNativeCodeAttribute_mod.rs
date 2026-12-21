use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Scripting+RequiredByNativeCodeAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Scripting", "RequiredByNativeCodeAttribute", feature = "UnityEngine+Scripting+RequiredByNativeCodeAttribute")]
    class RequiredByNativeCodeAttribute: crate::System::Attribute {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Optional_k__BackingField: bool,
            pub _GenerateProxy_k__BackingField: bool,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool2(optional: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool2(optional: bool) = ".ctor";
            inst fn set_GenerateProxy(value: bool);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Optional(value: bool);
        }
    }
}
