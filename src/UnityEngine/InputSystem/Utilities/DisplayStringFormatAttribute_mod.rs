use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+DisplayStringFormatAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "DisplayStringFormatAttribute", feature = "UnityEngine+InputSystem+Utilities+DisplayStringFormatAttribute")]
    class DisplayStringFormatAttribute: crate::System::Attribute {
        fields {
            pub _formatString_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(formatString: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(formatString: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_formatString() -> __il::Gc<__il::Il2CppString>;
            inst fn set_formatString(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
