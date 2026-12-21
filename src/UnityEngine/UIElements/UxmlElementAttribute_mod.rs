use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlElementAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlElementAttribute", feature = "UnityEngine+UIElements+UxmlElementAttribute")]
    class UxmlElementAttribute: crate::System::Attribute {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub visibility: crate::UnityEngine::UIElements::LibraryVisibility,
            pub supportedChildTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
        }
        methods {
            ctor fn New_Il2CppArray1(uxmlName: __il::Gc<__il::Il2CppString>, supportedTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            ctor fn New_Il2CppString0(uxmlName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppArray1(uxmlName: __il::Gc<__il::Il2CppString>, supportedTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = ".ctor";
            inst fn _ctor_Il2CppString0(uxmlName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
