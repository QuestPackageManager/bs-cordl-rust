use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextMesh")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextMesh", feature = "UnityEngine+TextMesh")]
    class TextMesh: crate::UnityEngine::Component, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_alignment() -> crate::UnityEngine::TextAlignment;
            static fn get_alignment_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::TextAlignment;
            inst fn set_alignment(value: crate::UnityEngine::TextAlignment);
            static fn set_alignment_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::TextAlignment);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
            static fn set_text_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
        }
    }
}
