use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+NativeHeaderAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "NativeHeaderAttribute", feature = "UnityEngine+Bindings+NativeHeaderAttribute")]
    class NativeHeaderAttribute: crate::System::Attribute {
        fields {
            pub _Header_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(header: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(header: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn set_Header(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
