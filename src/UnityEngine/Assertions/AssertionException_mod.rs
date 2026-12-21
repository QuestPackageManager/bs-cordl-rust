use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Assertions+AssertionException")]
cordl_type! {
    #[il2cpp("UnityEngine.Assertions", "AssertionException", feature = "UnityEngine+Assertions+AssertionException")]
    class AssertionException: crate::System::Exception {
        fields {
            pub m_UserMessage: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>, userMessage: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>, userMessage: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
