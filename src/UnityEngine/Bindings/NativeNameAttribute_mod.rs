use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+NativeNameAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "NativeNameAttribute", feature = "UnityEngine+Bindings+NativeNameAttribute")]
    class NativeNameAttribute: crate::System::Attribute {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
