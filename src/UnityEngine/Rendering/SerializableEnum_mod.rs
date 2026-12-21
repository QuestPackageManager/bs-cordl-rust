use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SerializableEnum")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SerializableEnum", feature = "UnityEngine+Rendering+SerializableEnum")]
    class SerializableEnum: __il::Il2CppObject {
        fields {
            pub m_EnumValueAsString: __il::Gc<__il::Il2CppString>,
            pub m_EnumTypeAsString: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(enumType: __il::Gc<crate::System::Type>);
            inst fn _ctor(enumType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_value() -> __il::Gc<crate::System::Enum>;
            inst fn set_value(value: __il::Gc<crate::System::Enum>);
        }
    }
}
