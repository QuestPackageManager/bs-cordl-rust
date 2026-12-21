use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+NativeMethodAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "NativeMethodAttribute", feature = "UnityEngine+Bindings+NativeMethodAttribute")]
    class NativeMethodAttribute: crate::System::Attribute {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsThreadSafe_k__BackingField: bool,
            pub _IsFreeFunction_k__BackingField: bool,
            pub _ThrowsException_k__BackingField: bool,
            pub _HasExplicitThis_k__BackingField: bool,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString__cordl_bool2(name: __il::Gc<__il::Il2CppString>, isFreeFunction: bool);
            ctor fn New_Il2CppString__cordl_bool__cordl_bool3(name: __il::Gc<__il::Il2CppString>, isFreeFunction: bool, isThreadSafe: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool2(name: __il::Gc<__il::Il2CppString>, isFreeFunction: bool) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool__cordl_bool3(name: __il::Gc<__il::Il2CppString>, isFreeFunction: bool, isThreadSafe: bool) = ".ctor";
            inst fn set_HasExplicitThis(value: bool);
            inst fn set_IsFreeFunction(value: bool);
            inst fn set_IsThreadSafe(value: bool);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ThrowsException(value: bool);
        }
    }
}
