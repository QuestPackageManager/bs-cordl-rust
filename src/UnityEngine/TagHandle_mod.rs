use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TagHandle")]
cordl_type! {
    #[il2cpp("UnityEngine", "TagHandle", feature = "UnityEngine+TagHandle")]
    struct TagHandle {
        fields {
            pub _tagIndex: u32,
        }
        methods {
            static fn TagToString(tagIndex: u32) -> __il::Gc<__il::Il2CppString>;
            static fn TagToString_Injected(tagIndex: u32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
