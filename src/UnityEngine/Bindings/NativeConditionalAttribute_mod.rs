use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+NativeConditionalAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "NativeConditionalAttribute", feature = "UnityEngine+Bindings+NativeConditionalAttribute")]
    class NativeConditionalAttribute: crate::System::Attribute {
        fields {
            pub _Condition_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _StubReturnStatement_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Enabled_k__BackingField: bool,
        }
        methods {
            ctor fn New_Il2CppString0(condition: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString1(condition: __il::Gc<__il::Il2CppString>, stubReturnStatement: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppString0(condition: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString1(condition: __il::Gc<__il::Il2CppString>, stubReturnStatement: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn set_Condition(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Enabled(value: bool);
            inst fn set_StubReturnStatement(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
