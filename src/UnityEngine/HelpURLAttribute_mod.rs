use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+HelpURLAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "HelpURLAttribute", feature = "UnityEngine+HelpURLAttribute")]
    class HelpURLAttribute: crate::System::Attribute {
        fields {
            pub m_Url: __il::Gc<__il::Il2CppString>,
            pub m_Dispatcher: bool,
            pub m_DispatchingFieldName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(url: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(url: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(7) fn get_URL() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
