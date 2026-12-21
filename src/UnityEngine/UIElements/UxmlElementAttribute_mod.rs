use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlElementAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlElementAttribute", feature = "UnityEngine+UIElements+UxmlElementAttribute")]
    class UxmlElementAttribute: crate::System::Attribute {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(uxmlName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(uxmlName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
