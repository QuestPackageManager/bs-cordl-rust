use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+CustomStyleAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "CustomStyleAttribute", feature = "UnityEngine+Timeline+CustomStyleAttribute")]
    class CustomStyleAttribute: crate::System::Attribute {
        fields {
            pub ussStyle: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(ussStyle: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(ussStyle: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
